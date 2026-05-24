# R4 — RALPH mode · Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Estado RALPH persistente + comandos `apohara ralph` + hook `stop` que mantiene a Claude trabajando hasta completar los checkboxes del plan (con guarda `max_iterations` y fail-safe).

**Architecture:** `ralph::RalphState` (tareas extraídas de checkboxes, persistido en `.apohara/ralph-state.json` repo-local) + `hooks::stop` (gate que devuelve `decision:block` mientras queden pendientes) + subcomando `apohara ralph`. Spec: `docs/superpowers/specs/2026-05-24-r4-ralph-mode-design.md`.

**Tech Stack:** Rust 2021, serde/serde_json (presentes). Sin deps nuevas.

---

## Mapa de archivos

| Archivo | Responsabilidad | Acción |
|---------|-----------------|--------|
| `src/ralph/mod.rs` | RalphState, checkboxes, persistencia, progreso | Crear (T1) |
| `src/lib.rs` | export | `pub mod ralph;` (T1) |
| `src/config.rs` | `[ralph] max_iterations` | Modificar (T2) |
| `src/hooks/input.rs` | `StopInput` | Modificar (T3) |
| `src/hooks/output.rs` | `StopOutput` | Modificar (T3) |
| `src/hooks/stop.rs` | gate del hook stop | Crear (T3) |
| `src/hooks/mod.rs` | arm `"stop"` en run() | Modificar (T3) |
| `hooks/hooks.json` | evento `Stop` | Modificar (T3) |
| `src/main.rs` | subcomando `ralph` + ralph_log | Modificar (T4) |
| `.gitignore` | ignorar ralph-state.json | Modificar (T4) |

---

## Task 1: Módulo `ralph` (estado + checkboxes + persistencia)

**Files:**
- Create: `src/ralph/mod.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Crear `src/ralph/mod.rs` con tipos, lógica y tests**

```rust
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", tag = "status", content = "reason")]
pub enum TaskStatus {
    Pending,
    Done,
    Blocked(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RalphTask {
    pub text: String,
    pub status: TaskStatus,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RalphState {
    pub plan_path: String,
    pub tasks: Vec<RalphTask>,
    pub block_count: u32,
    pub max_iterations: u32,
}

pub fn ralph_state_path(base: &Path) -> PathBuf {
    base.join(".apohara").join("ralph-state.json")
}

/// Extrae tareas de líneas checkbox: `- [ ]`/`- [x]`/`* [ ]` (case-insensitive en la x).
pub fn extract_checkboxes(md: &str) -> Vec<RalphTask> {
    let mut tasks = Vec::new();
    for line in md.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) else {
            continue;
        };
        let parsed = if let Some(r) = rest.strip_prefix("[ ] ") {
            Some((TaskStatus::Pending, r))
        } else if let Some(r) = rest.strip_prefix("[x] ").or_else(|| rest.strip_prefix("[X] ")) {
            Some((TaskStatus::Done, r))
        } else {
            None
        };
        if let Some((status, text)) = parsed {
            tasks.push(RalphTask { text: text.trim().to_string(), status });
        }
    }
    tasks
}

impl RalphState {
    pub fn load_at(path: &Path) -> Option<RalphState> {
        std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn save_at(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, path)
    }

    pub fn next_pending(&self) -> Option<(usize, &RalphTask)> {
        self.tasks.iter().enumerate().find(|(_, t)| t.status == TaskStatus::Pending)
    }

    pub fn mark_done(&mut self, n: Option<usize>) -> Result<usize, String> {
        let idx = match n {
            Some(i) => i,
            None => self
                .next_pending()
                .map(|(i, _)| i)
                .ok_or_else(|| "no hay tareas pendientes".to_string())?,
        };
        let task = self.tasks.get_mut(idx).ok_or_else(|| format!("índice fuera de rango: {idx}"))?;
        task.status = TaskStatus::Done;
        Ok(idx)
    }

    pub fn mark_blocked(&mut self, n: usize, reason: String) -> Result<(), String> {
        let task = self.tasks.get_mut(n).ok_or_else(|| format!("índice fuera de rango: {n}"))?;
        task.status = TaskStatus::Blocked(reason);
        Ok(())
    }

    pub fn progress(&self) -> (usize, usize) {
        let done = self.tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
        (done, self.tasks.len())
    }

    pub fn pending_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.status == TaskStatus::Pending).count()
    }

    pub fn is_complete(&self) -> bool {
        self.pending_count() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_checkboxes() {
        let md = "# Plan\n- [ ] tarea uno\nprosa suelta\n- [x] tarea dos\n* [ ] tarea tres\n";
        let tasks = extract_checkboxes(md);
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0].text, "tarea uno");
        assert_eq!(tasks[0].status, TaskStatus::Pending);
        assert_eq!(tasks[1].status, TaskStatus::Done);
        assert_eq!(tasks[2].text, "tarea tres");
    }

    #[test]
    fn test_next_pending_skips_done_blocked() {
        let s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Done },
                RalphTask { text: "b".into(), status: TaskStatus::Blocked("x".into()) },
                RalphTask { text: "c".into(), status: TaskStatus::Pending },
            ],
            ..Default::default()
        };
        assert_eq!(s.next_pending().unwrap().0, 2);
    }

    #[test]
    fn test_mark_done_first_pending() {
        let mut s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Pending },
                RalphTask { text: "b".into(), status: TaskStatus::Pending },
            ],
            ..Default::default()
        };
        assert_eq!(s.mark_done(None).unwrap(), 0);
        assert_eq!(s.tasks[0].status, TaskStatus::Done);
    }

    #[test]
    fn test_mark_done_index_and_blocked() {
        let mut s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Pending },
                RalphTask { text: "b".into(), status: TaskStatus::Pending },
            ],
            ..Default::default()
        };
        s.mark_done(Some(1)).unwrap();
        assert_eq!(s.tasks[1].status, TaskStatus::Done);
        s.mark_blocked(0, "razon".into()).unwrap();
        assert_eq!(s.tasks[0].status, TaskStatus::Blocked("razon".into()));
        assert!(s.mark_done(Some(99)).is_err());
    }

    #[test]
    fn test_progress_complete_pending() {
        let s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Done },
                RalphTask { text: "b".into(), status: TaskStatus::Blocked("x".into()) },
            ],
            ..Default::default()
        };
        assert_eq!(s.progress(), (1, 2));
        assert_eq!(s.pending_count(), 0);
        assert!(s.is_complete()); // Blocked no cuenta como pendiente
    }

    #[test]
    fn test_save_load_roundtrip() {
        let p = std::env::temp_dir().join("apohara_ralph_rt.json");
        std::fs::remove_file(&p).ok();
        let s = RalphState {
            plan_path: "x.md".into(),
            tasks: vec![RalphTask { text: "x".into(), status: TaskStatus::Pending }],
            block_count: 0,
            max_iterations: 50,
        };
        s.save_at(&p).unwrap();
        let loaded = RalphState::load_at(&p).unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.max_iterations, 50);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn test_load_corrupt_none() {
        let p = std::env::temp_dir().join("apohara_ralph_corrupt.json");
        std::fs::write(&p, "nope{{").unwrap();
        assert!(RalphState::load_at(&p).is_none());
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn test_ralph_state_path() {
        let p = ralph_state_path(Path::new("/tmp/proj"));
        assert!(p.ends_with("ralph-state.json"));
        assert!(p.to_string_lossy().contains(".apohara"));
    }
}
```

- [ ] **Step 2: Declarar el módulo en `src/lib.rs`**

Añadir junto a los otros `pub mod`:

```rust
pub mod ralph;
```

- [ ] **Step 3: Correr los tests**

Run: `cargo test --lib ralph`
Expected: PASS — 8 tests.

- [ ] **Step 4: Commit**

```bash
git add src/ralph/mod.rs src/lib.rs
git commit -m "feat(ralph): estado RALPH (checkboxes + persistencia)" \
  -m "RalphState/RalphTask/TaskStatus, extract_checkboxes (- [ ] / - [x]), load_at/save_at (atomico, ruta inyectable), next_pending/mark_done/mark_blocked/progress/is_complete. Blocked no cuenta como pendiente." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 2: Config `[ralph] max_iterations`

**Files:**
- Modify: `src/config.rs`

- [ ] **Step 1: Escribir los tests que fallan**

Añadir dentro de `mod tests` en `src/config.rs` (antes del `}` de cierre del módulo):

```rust
    #[test]
    fn test_ralph_config_parses() {
        let cfg: Config = toml::from_str("[ralph]\nmax_iterations = 10\n").unwrap();
        assert_eq!(cfg.ralph.max_iterations, 10);
    }

    #[test]
    fn test_ralph_config_default() {
        let cfg: Config = toml::from_str("").unwrap();
        assert_eq!(cfg.ralph.max_iterations, 50);
    }
```

- [ ] **Step 2: Correr los tests para verificar que fallan**

Run: `cargo test --lib config::tests::test_ralph 2>&1 | tail -5`
Expected: FAIL al compilar — `no field 'ralph' on type Config`.

- [ ] **Step 3: Implementar**

En `src/config.rs`, añadir el campo `ralph` al struct `Config` (junto a `hooks`):

```rust
    #[serde(default)]
    pub hooks: HooksConfig,
    #[serde(default)]
    pub ralph: RalphConfig,
}
```

Y añadir las structs (p.ej. después de `PreToolConfig`):

```rust
fn default_max_iterations() -> u32 {
    50
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RalphConfig {
    #[serde(default = "default_max_iterations")]
    pub max_iterations: u32,
}

impl Default for RalphConfig {
    fn default() -> Self {
        RalphConfig { max_iterations: default_max_iterations() }
    }
}
```

- [ ] **Step 4: Correr los tests**

Run: `cargo test --lib config::tests`
Expected: PASS — todos los tests de config (los previos + los 2 nuevos).

- [ ] **Step 5: Commit**

```bash
git add src/config.rs
git commit -m "feat(config): seccion [ralph] max_iterations" \
  -m "RalphConfig con max_iterations (default 50) para la guarda anti-loop del gate stop." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 3: Hook `stop` (gate) + wiring

**Files:**
- Modify: `src/hooks/input.rs` (`StopInput`)
- Modify: `src/hooks/output.rs` (`StopOutput`)
- Create: `src/hooks/stop.rs`
- Modify: `src/hooks/mod.rs` (arm `"stop"`)
- Modify: `hooks/hooks.json` (evento `Stop`)

- [ ] **Step 1: Añadir `StopInput` a `src/hooks/input.rs`**

Añadir esta struct **antes** del bloque `#[cfg(test)] mod tests` que ya existe en `input.rs`:

```rust
#[derive(Debug, Deserialize)]
pub struct StopInput {
    #[serde(default)]
    pub cwd: String,
}
```

- [ ] **Step 2: Añadir `StopOutput` a `src/hooks/output.rs` (con test)**

Añadir las structs (antes del `#[cfg(test)]`):

```rust
#[derive(Debug, Serialize)]
pub struct StopOutput {
    pub decision: String,
    pub reason: String,
}

impl StopOutput {
    pub fn block(reason: String) -> Self {
        StopOutput { decision: "block".to_string(), reason }
    }
}
```

Y un test dentro de `mod tests` (antes del `}` de cierre):

```rust
    #[test]
    fn test_stop_output() {
        let s = serde_json::to_string(&StopOutput::block("sigue".to_string())).unwrap();
        assert!(s.contains("\"decision\":\"block\""), "got: {s}");
        assert!(s.contains("\"reason\":\"sigue\""));
    }
```

- [ ] **Step 3: Crear `src/hooks/stop.rs` (con tests)**

```rust
use crate::hooks::input::StopInput;
use crate::hooks::output::StopOutput;
use crate::ralph::{ralph_state_path, RalphState};
use std::path::Path;

pub fn handle(input: &StopInput) -> Option<String> {
    let base = if input.cwd.is_empty() {
        Path::new(".")
    } else {
        Path::new(&input.cwd)
    };
    let path = ralph_state_path(base);
    let mut state = RalphState::load_at(&path)?; // sin run RALPH → None (permite parar)
    if state.pending_count() == 0 {
        return None; // completo → permite parar
    }
    if state.block_count >= state.max_iterations {
        return None; // tope alcanzado → permite parar
    }
    let next_text = state.next_pending()?.1.text.clone();
    state.block_count += 1;
    let _ = state.save_at(&path);
    serde_json::to_string(&StopOutput::block(format!("RALPH: continuá con: {next_text}"))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ralph::{RalphTask, TaskStatus};

    fn input_for(dir: &Path) -> StopInput {
        StopInput { cwd: dir.to_string_lossy().to_string() }
    }

    #[test]
    fn test_no_state_allows_stop() {
        let dir = std::env::temp_dir().join("apohara_stop_nostate");
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(handle(&input_for(&dir)), None);
    }

    #[test]
    fn test_pending_blocks_and_increments() {
        let dir = std::env::temp_dir().join("apohara_stop_pending");
        std::fs::create_dir_all(&dir).unwrap();
        let s = RalphState {
            max_iterations: 50,
            tasks: vec![RalphTask { text: "hacer X".into(), status: TaskStatus::Pending }],
            ..Default::default()
        };
        s.save_at(&ralph_state_path(&dir)).unwrap();
        let out = handle(&input_for(&dir)).unwrap();
        assert!(out.contains("\"decision\":\"block\""), "got: {out}");
        assert!(out.contains("hacer X"));
        let reloaded = RalphState::load_at(&ralph_state_path(&dir)).unwrap();
        assert_eq!(reloaded.block_count, 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_complete_allows_stop() {
        let dir = std::env::temp_dir().join("apohara_stop_complete");
        std::fs::create_dir_all(&dir).unwrap();
        let s = RalphState {
            max_iterations: 50,
            tasks: vec![RalphTask { text: "x".into(), status: TaskStatus::Done }],
            ..Default::default()
        };
        s.save_at(&ralph_state_path(&dir)).unwrap();
        assert_eq!(handle(&input_for(&dir)), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_max_iterations_allows_stop() {
        let dir = std::env::temp_dir().join("apohara_stop_max");
        std::fs::create_dir_all(&dir).unwrap();
        let s = RalphState {
            max_iterations: 3,
            block_count: 3,
            tasks: vec![RalphTask { text: "x".into(), status: TaskStatus::Pending }],
            ..Default::default()
        };
        s.save_at(&ralph_state_path(&dir)).unwrap();
        assert_eq!(handle(&input_for(&dir)), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
```

- [ ] **Step 4: Añadir el arm `"stop"` y el módulo en `src/hooks/mod.rs`**

Añadir `pub mod stop;` junto a los otros `pub mod`. Y en `run()`, añadir el arm antes de `other =>`:

```rust
        "stop" => {
            let input = serde_json::from_str(stdin)?;
            Ok(stop::handle(&input))
        }
```

- [ ] **Step 5: Registrar el evento `Stop` en `hooks/hooks.json`**

Añadir dentro de `"hooks"` (junto a SessionStart/PreToolUse/etc.):

```json
    "Stop": [
      { "matcher": "", "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bin/apohara", "args": ["hook", "stop"], "timeout": 10 }] }
    ]
```

- [ ] **Step 6: Correr los tests + build**

Run: `cargo test --lib hooks::stop && cargo test --lib hooks::output::tests::test_stop_output && cargo build 2>&1 | grep "warning:" || echo "sin warnings"`
Expected: 4 tests de `hooks::stop` + el de output en verde; build sin warnings.

- [ ] **Step 7: Commit**

```bash
git add src/hooks/input.rs src/hooks/output.rs src/hooks/stop.rs src/hooks/mod.rs hooks/hooks.json
git commit -m "feat(hooks): gate stop de RALPH (auto-continuacion)" \
  -m "hook stop: si hay run RALPH con pendientes y block_count<max_iterations -> decision:block con la siguiente tarea (incrementa block_count); sin run / completo / tope -> permite parar. Fail-safe via run_hook (Err->permite parar). Evento Stop cableado en hooks.json." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 4: Subcomando `apohara ralph` + logging

**Files:**
- Modify: `src/main.rs`
- Modify: `.gitignore`

- [ ] **Step 1: Añadir el subcomando `Ralph` y su despacho en `src/main.rs`**

Añadir al enum `Commands` (después de `Status`):

```rust
    /// Gestiona un run RALPH (modo AFK) sobre un plan con checkboxes
    Ralph {
        #[command(subcommand)]
        action: RalphAction,
    },
```

Añadir el enum de acciones (después del enum `Commands`):

```rust
#[derive(Subcommand)]
enum RalphAction {
    /// Inicia un run desde un plan (.md con checkboxes - [ ])
    Start { plan: String },
    /// Muestra el progreso del run actual
    Status,
    /// Marca una tarea como hecha (n, o la primera pendiente)
    Done { n: Option<usize> },
    /// Marca una tarea como bloqueada
    Block { n: usize, reason: String },
}
```

Despachar `ralph` en el primer `match &cli.command` (junto a Version/Hook/Call/Status):

```rust
        Commands::Ralph { action } => {
            return run_ralph(action, cli.config.as_deref());
        }
```

Y añadirlo al arm `unreachable!()` del segundo match:

```rust
        Commands::Version
        | Commands::Hook { .. }
        | Commands::Call { .. }
        | Commands::Status
        | Commands::Ralph { .. } => unreachable!(),
```

- [ ] **Step 2: Implementar `run_ralph` + `ralph_log` (al final de `src/main.rs`)**

```rust
fn ralph_log(base: &std::path::Path, action: &str, detail: &str) {
    use std::io::Write;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let log = base.join(".plans").join("RALPH-LOG.md");
    if let Some(parent) = log.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let header_needed = !log.exists();
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&log) {
        if header_needed {
            let _ = writeln!(f, "# RALPH Log\n\n| Timestamp | Action | Result |\n|-----------|--------|--------|");
        }
        let _ = writeln!(f, "| {ts} | {action} | {detail} |");
    }
}

fn run_ralph(action: &RalphAction, config: Option<&str>) -> ExitCode {
    use apohara_lib::ralph::{extract_checkboxes, ralph_state_path, RalphState, TaskStatus};
    let base = std::path::Path::new(".");
    let path = ralph_state_path(base);

    match action {
        RalphAction::Start { plan } => {
            let md = match std::fs::read_to_string(plan) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("[APOHARA] no pude leer {plan}: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let tasks = extract_checkboxes(&md);
            if tasks.is_empty() {
                eprintln!("[APOHARA] el plan no tiene checkboxes `- [ ]`");
                return ExitCode::FAILURE;
            }
            let max_iterations = resolve_and_load(config)
                .map(|(_, c)| c.ralph.max_iterations)
                .unwrap_or(50);
            let state = RalphState {
                plan_path: plan.clone(),
                tasks,
                block_count: 0,
                max_iterations,
            };
            if let Err(e) = state.save_at(&path) {
                eprintln!("[APOHARA] no pude guardar estado: {e}");
                return ExitCode::FAILURE;
            }
            let (done, total) = state.progress();
            println!("[APOHARA] RALPH: {total} tareas ({done} ya hechas). Estado: {}", path.display());
            ExitCode::SUCCESS
        }
        RalphAction::Status => match RalphState::load_at(&path) {
            None => {
                println!("[APOHARA] no hay run RALPH activo");
                ExitCode::SUCCESS
            }
            Some(s) => {
                let (done, total) = s.progress();
                println!("[APOHARA] RALPH {done}/{total} hechas, {} pendientes", s.pending_count());
                if let Some((i, task)) = s.next_pending() {
                    println!(" siguiente: #{i} {}", task.text);
                }
                for (i, task) in s.tasks.iter().enumerate() {
                    if let TaskStatus::Blocked(r) = &task.status {
                        println!(" bloqueada #{i}: {} ({r})", task.text);
                    }
                }
                ExitCode::SUCCESS
            }
        },
        RalphAction::Done { n } => {
            let mut s = match RalphState::load_at(&path) {
                Some(s) => s,
                None => {
                    eprintln!("[APOHARA] no hay run RALPH activo");
                    return ExitCode::FAILURE;
                }
            };
            match s.mark_done(*n) {
                Ok(idx) => {
                    let text = s.tasks[idx].text.clone();
                    let _ = s.save_at(&path);
                    ralph_log(base, &format!("done #{idx}"), &text);
                    let (done, total) = s.progress();
                    println!("[APOHARA] tarea #{idx} hecha ({done}/{total})");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("[APOHARA] {e}");
                    ExitCode::FAILURE
                }
            }
        }
        RalphAction::Block { n, reason } => {
            let mut s = match RalphState::load_at(&path) {
                Some(s) => s,
                None => {
                    eprintln!("[APOHARA] no hay run RALPH activo");
                    return ExitCode::FAILURE;
                }
            };
            match s.mark_blocked(*n, reason.clone()) {
                Ok(()) => {
                    let text = s.tasks[*n].text.clone();
                    let _ = s.save_at(&path);
                    ralph_log(base, &format!("block #{n}"), &format!("{text} — {reason}"));
                    println!("[APOHARA] tarea #{n} bloqueada");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("[APOHARA] {e}");
                    ExitCode::FAILURE
                }
            }
        }
    }
}
```

- [ ] **Step 3: Ignorar `ralph-state.json` en `.gitignore`**

Añadir bajo la sección de runtime:

```
/.apohara/ralph-state.json
```

- [ ] **Step 4: Build + verificación manual (en un dir temporal para no ensuciar el repo)**

```bash
cargo build 2>&1 | grep "warning:" || echo "sin warnings"
BIN="$PWD/target/debug/apohara"
T=$(mktemp -d)
printf '# Plan demo\n- [ ] tarea uno\n- [ ] tarea dos\n- [x] ya hecha\n' > "$T/plan.md"
cd "$T"
"$BIN" ralph start "$T/plan.md"
"$BIN" ralph status
echo "--- hook stop con pendientes (espera decision:block) ---"
echo '{"cwd":"'"$T"'"}' | "$BIN" hook stop
"$BIN" ralph done
"$BIN" ralph done
echo "--- hook stop sin pendientes (espera sin output) ---"
echo '{"cwd":"'"$T"'"}' | "$BIN" hook stop; echo "exit=$?"
"$BIN" ralph status
echo "--- RALPH-LOG ---"
cat "$T/.plans/RALPH-LOG.md"
cd - >/dev/null; rm -rf "$T"
```
Expected:
- `ralph start` → "RALPH: 3 tareas (1 ya hechas)".
- primer `hook stop` → `{"decision":"block","reason":"RALPH: continuá con: tarea uno"}`.
- tras 2 `done` → `status` muestra 3/3 (las 2 pendientes + la pre-hecha) y 0 pendientes.
- segundo `hook stop` → sin output, `exit=0`.
- `RALPH-LOG.md` con filas `done #0` y `done #1`.

- [ ] **Step 5: Commit**

```bash
git add src/main.rs .gitignore
git commit -m "feat(cli): subcomando apohara ralph (start/status/done/block)" \
  -m "Gestiona el run RALPH en cwd (.apohara/ralph-state.json): start extrae checkboxes del plan (max_iterations de config, fail-soft 50), status muestra progreso, done/block mutan estado y loguean a .plans/RALPH-LOG.md. ralph-state.json gitignored." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Verificación final (no requiere commit)

- [ ] **Suite completa:** `cargo test` → todos en verde (los previos + ralph(8) + config(2) + stop(4) + stop_output(1)).
- [ ] **Clippy:** `cargo clippy 2>&1 | grep "warning:" || echo "sin warnings"` → sin warnings.
- [ ] **Smoke release:** `cargo build --release && ./target/release/apohara version` → `apohara 1.0.0`.

---

## Cobertura del spec (self-review)

| Requisito spec | Task |
|----------------|------|
| §2.1 build/clippy/test limpios | Verificación final |
| §2.2 extract_checkboxes [ ]/[x] | T1 |
| §2.3 ralph start + status | T4 |
| §2.4 done/block + RALPH-LOG | T4 |
| §2.5 gate stop (block/allow/tope/sin-run) | T3 |
| §2.6 fail-safe | T3 (run_hook de R2 traga Err) |
| §2.7 evento Stop + [ralph] config | T2, T3 |
| §5.1 ralph module | T1 |
| §5.2 stop hook (StopInput/StopOutput/stop.rs/run arm) | T3 |
| §5.3 hooks.json Stop | T3 |
| §5.4 config [ralph] | T2 |
| §5.5 main ralph subcommand | T4 |
| §7 casos de test | T1, T3 |
