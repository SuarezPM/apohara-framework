# R4 — RALPH mode: estado, comandos y gate `stop`

> **Fecha:** 2026-05-24 · **Fase:** R4 del roadmap Rust-real · **Estado:** diseño aprobado

## 1. Contexto y problema

RALPH ya está definido en el repo (`skills/ralph-mode/SKILL.md`, `agents/ralph.md`,
`commands/ralph.md`): es el modo **AFK** (nunca preguntar, nunca parar ante errores recuperables,
ciclo implementar→verificar→commit→siguiente). El **agente** (Claude) ejecuta; falta la parte que es
**código**: persistir el estado del run, exponer comandos, y el mecanismo de "no parar".

`commands/ralph.md` ya promete: estado en `.apohara/ralph-state.json`, `/ralph --status`, recuperación
si la sesión se corta. R4 implementa eso en el binario y añade el **gate `stop`** (extiende los hooks
de R2 con el evento `Stop`).

## 2. Objetivo y criterios de éxito

Estado RALPH persistente + comandos `apohara ralph` + hook `stop` que mantiene a Claude trabajando
hasta completar las tareas (con guardas anti-loop y fail-safe).

**Criterios de éxito verificables:**

1. `cargo build`/`clippy` sin warnings nuevos; `cargo test` en verde.
2. `extract_checkboxes` parsea `- [ ]` (pendiente) y `- [x]` (hecha) de un markdown.
3. `apohara ralph start <plan>` crea `.apohara/ralph-state.json` con las tareas; `apohara ralph status` muestra progreso done/total.
4. `apohara ralph done [<n>]` y `block <n> <razón>` actualizan el estado y loguean a `.plans/RALPH-LOG.md`.
5. Hook `stop`: run activo + pendientes y `block_count < max` → `decision:block` con la siguiente tarea; sin pendientes → permite parar; tope alcanzado → permite parar; sin run RALPH → permite parar.
6. **Fail-safe:** cualquier error en el hook `stop` → permite parar (jamás atrapar al usuario).
7. Evento `Stop` cableado en `hooks/hooks.json`; `[ralph] max_iterations` en config.

## 3. Decisiones de diseño

| # | Decisión | Elegido |
|---|----------|---------|
| D1 | Gate de auto-continuación | **Sí**: hook `stop` que bloquea el parar mientras queden pendientes, con guardas. |
| D2 | Unidad de tarea | **Checkboxes** `- [ ]`/`- [x]` del plan markdown. |
| D3 | Marcado de tareas | **Comandos explícitos** (`apohara ralph done/block`), no auto-detección desde git. |
| D4 | Ubicación del estado | **`.apohara/ralph-state.json` repo-local** (project-specific; distinto del `~/.apohara/state.json` de sesión de R2). Gitignored. |
| D5 | Logging | `done`/`block`/COMPLETE escriben una fila en `.plans/RALPH-LOG.md` (tabla ya existente). |
| D6 | Ejecución | El binario **no ejecuta tareas** (lo hace el agente). El único mecanismo automático es el gate `stop`. |
| D7 | Guardas anti-loop | `max_iterations` (default 50, configurable en `[ralph]`); cada block incrementa `block_count`; al alcanzar el tope → permite parar. Fail-safe absoluto ante errores. |

## 4. Arquitectura y flujo de datos

```
apohara ralph start <plan>
  → leer config (max_iterations; fail-soft a 50)
  → extract_checkboxes(plan.md) → tasks[] (Pending/Done según [ ]/[x])
  → guardar .apohara/ralph-state.json (block_count=0)

(el agente, guiado por el skill ralph-mode, trabaja; tras cada tarea:)
apohara ralph done [n]  → marca Done + fila en RALPH-LOG.md
apohara ralph block n r → marca Blocked(r) + fila en RALPH-LOG.md

(cuando Claude intenta terminar:)
hooks.json Stop → apohara hook stop   (stdin: {stop_hook_active, cwd, ...})
  → cargar ralph-state.json (en <cwd>/.apohara/)
  → sin estado | sin pendientes | block_count>=max → None (permite parar; si recién completó → log COMPLETE)
  → pendientes & block_count<max → block_count++, guardar, {"decision":"block","reason":"RALPH: continuá con <tarea>"}
  → cualquier error → None (fail-safe: permitir parar)
```

## 5. Diseño de componentes

### 5.1 `src/ralph/mod.rs` — estado y lógica

```rust
#[derive(Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase", tag = "status", content = "reason")]
pub enum TaskStatus { Pending, Done, Blocked(String) }

#[derive(Serialize, Deserialize)]
pub struct RalphTask { pub text: String, pub status: TaskStatus }

#[derive(Serialize, Deserialize, Default)]
pub struct RalphState {
    pub plan_path: String,
    pub tasks: Vec<RalphTask>,
    pub block_count: u32,
    pub max_iterations: u32,
}

pub fn ralph_state_path(base: &Path) -> PathBuf;            // base/.apohara/ralph-state.json
pub fn extract_checkboxes(md: &str) -> Vec<RalphTask>;      // - [ ]→Pending, - [x]/[X]→Done
impl RalphState {
    pub fn load_at(path: &Path) -> Option<RalphState>;      // None si falta/corrupto
    pub fn save_at(&self, path: &Path) -> std::io::Result<()>;  // atómico tmp+rename (como R2 state)
    pub fn next_pending(&self) -> Option<(usize, &RalphTask)>;
    pub fn mark_done(&mut self, n: Option<usize>) -> Result<usize, String>;  // n o primer pendiente
    pub fn mark_blocked(&mut self, n: usize, reason: String) -> Result<(), String>;
    pub fn progress(&self) -> (usize, usize);               // (done, total)
    pub fn pending_count(&self) -> usize;
    pub fn is_complete(&self) -> bool;                      // sin Pending (Blocked no cuenta como pendiente)
}
```

`extract_checkboxes`: por línea, trim; si matchea `- [ ] `/`- [x] `/`* [ ] ` (con `[xX ]`), el resto es
`text`; `[ ]`→Pending, `[x]`/`[X]`→Done. Otras líneas se ignoran.

### 5.2 `src/hooks/stop.rs` + integración en hooks

- `input.rs`: añadir `StopInput { #[serde(default)] cwd: String }` (el `cwd` que pasa Claude Code; la guarda anti-runaway es `max_iterations`, no `stop_hook_active`).
- `output.rs`: añadir `StopOutput { decision: String /*"block"*/, reason: String }` (top-level `decision`,
  serializa con serde; sin camelCase — `decision`/`reason` ya son lowercase).
- `stop.rs`: `pub fn handle(input: &StopInput) -> Option<String>`:
  - base = si `cwd` no vacío → PathBuf::from(cwd) si no `.`.
  - `RalphState::load_at(ralph_state_path(base))`; `None` → return `None` (permite parar).
  - si `is_complete()` o `pending_count()==0` → `None` (permite parar; si transición a completo, log COMPLETE).
  - si `block_count >= max_iterations` → `None` (permite parar; log "tope alcanzado").
  - si hay pendiente → `block_count += 1`, `save_at`, `Some(StopOutput::block("RALPH: continuá con <texto>"))` serializado.
- `mod.rs` `run()`: añadir arm `"stop" => { let input = serde_json::from_str(stdin)?; Ok(stop::handle(&input)) }`.
- El `run_hook` de R2 ya es fail-safe (Err/None → no imprime, exit 0) → cubre el criterio fail-safe.

### 5.3 `hooks/hooks.json` — evento `Stop`

Añadir:
```json
"Stop": [
  { "matcher": "", "hooks": [{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bin/apohara", "args": ["hook", "stop"], "timeout": 10 }] }
]
```

### 5.4 `src/config.rs` — `[ralph]`

```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RalphConfig { #[serde(default = "default_max_iterations")] pub max_iterations: u32 }
fn default_max_iterations() -> u32 { 50 }
impl Default for RalphConfig { fn default() -> Self { RalphConfig { max_iterations: 50 } } }
// Config gana: #[serde(default)] pub ralph: RalphConfig
```
```toml
[ralph]
max_iterations = 50
```

### 5.5 `src/main.rs` — subcomando `ralph`

```rust
Ralph { #[command(subcommand)] action: RalphAction },
enum RalphAction {
    Start { plan: String },
    Status,
    Done { n: Option<usize> },
    Block { n: usize, reason: String },
}
```
- `ralph` se despacha tras cargar config (necesita `max_iterations` para `start`; status/done/block igual lo
  toleran). Corre en el cwd del proceso → `base = "."`.
- `start`: lee `<plan>`, `extract_checkboxes`, arma `RalphState{plan_path, tasks, block_count:0, max_iterations: cfg.ralph.max_iterations}`, guarda. Imprime "RALPH: N tareas (M ya hechas)".
- `status`: carga estado; imprime progreso done/total, tarea actual pendiente, y bloqueadas. Sin estado → "no hay run RALPH activo".
- `done`/`block`: cargan, mutan, guardan, y **append a `.plans/RALPH-LOG.md`** una fila `| <ts> | done/block #n | <texto/razón> |` (crea el archivo con header si falta).

## 6. Fuera de alcance (YAGNI)

- ❌ El binario ejecutando tareas, commits, sudo (lo hace el agente).
- ❌ Ejecución paralela / orden topológico de dependencias.
- ❌ Mutar los checkboxes del plan `.md` (el estado vive en `ralph-state.json`).
- ❌ Notificaciones desktop de RALPH (el hook `notification` de R2 ya cubre avisos).
- ❌ Auto-detección de progreso desde git.

## 7. Testing

| Caso | Esperado |
|------|----------|
| `extract_checkboxes` con `- [ ]` y `- [x]` y prosa | tasks correctas (Pending/Done), prosa ignorada |
| `next_pending` salta Done/Blocked | devuelve el primer Pending |
| `mark_done(None)` | marca el primer pendiente |
| `mark_done(n)` / `mark_blocked(n, r)` | marca el índice n |
| `progress` / `is_complete` / `pending_count` | conteos correctos; Blocked no cuenta como pendiente |
| `save_at`/`load_at` round-trip; corrupto→None | persiste y recupera; corrupto → None |
| stop::handle sin estado | None (permite parar) |
| stop::handle con pendientes y block_count<max | Some(decision:block) + block_count++ |
| stop::handle sin pendientes | None |
| stop::handle con block_count>=max | None |
| StopOutput serializa `{"decision":"block","reason":...}` | top-level decision |

Manual: `apohara ralph start <plan-con-checkboxes>` → `status` → `done` → `echo '{"stop_hook_active":false,"cwd":"'$PWD'"}' | apohara hook stop` (ver `decision:block`), luego marcar todo done y verificar que permite parar.

## 8. Criterios de aceptación

Los 7 de §2, más: suite de tests de §7 en verde, `cargo clippy` sin warnings nuevos, y los comandos
`ralph` + el hook `stop` verificados manualmente. La guarda contra runaway es `max_iterations`.
