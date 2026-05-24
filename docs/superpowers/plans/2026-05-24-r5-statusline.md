# R5 — Statusline (HUD) en Rust · Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Subcomando `apohara statusline` que lee el JSON del statusLine de Claude Code por stdin y dibuja la barra (repo, ralph N/M, contexto coloreado, costo, modelo), cableado en `~/.claude/settings.json`.

**Architecture:** `statusline::render` (puro) + `StatusInput` (serde, todo opcional) renderizan desde el stdin + el progreso de `ralph-state.json`; `main` hace el IO. `install.sh` cablea settings.json con backup. Spec: `docs/superpowers/specs/2026-05-24-r5-statusline-design.md`.

**Tech Stack:** Rust 2021, serde/serde_json (presentes). Sin deps nuevas.

---

## Mapa de archivos

| Archivo | Responsabilidad | Acción |
|---------|-----------------|--------|
| `src/statusline.rs` | StatusInput + render + context_bar | Crear (T1) |
| `src/lib.rs` | `pub mod statusline;` | Modificar (T1) |
| `src/main.rs` | subcomando `Statusline` + run_statusline | Modificar (T2) |
| `install.sh` | cablear ~/.claude/settings.json (jq + .bak) | Modificar (T3) |
| `hud/apohara-hud.mjs` | HUD viejo (roto) | **Eliminar** (T3) |
| `docs/HUD.md` | docs del HUD | Reescribir (T3) |

---

## Task 1: Módulo `statusline` (parsing + render puro)

**Files:**
- Create: `src/statusline.rs`
- Modify: `src/lib.rs`

- [ ] **Step 1: Crear `src/statusline.rs` con structs, render y tests**

```rust
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct StatusInput {
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub model: ModelInfo,
    #[serde(default)]
    pub workspace: Workspace,
    #[serde(default)]
    pub cost: Cost,
    #[serde(default)]
    pub context_window: ContextWindow,
}

#[derive(Debug, Default, Deserialize)]
pub struct ModelInfo {
    #[serde(default)]
    pub display_name: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct Workspace {
    #[serde(default)]
    pub current_dir: String,
    #[serde(default)]
    pub repo: Option<Repo>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Repo {
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct Cost {
    #[serde(default)]
    pub total_cost_usd: f64,
}

#[derive(Debug, Default, Deserialize)]
pub struct ContextWindow {
    #[serde(default)]
    pub used_percentage: Option<f64>,
}

const BAR_WIDTH: usize = 6;

fn context_bar(pct: f64) -> String {
    let pct = pct.clamp(0.0, 100.0);
    let filled = (((pct / 100.0) * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH);
    let color = if pct < 60.0 {
        "\x1b[32m"
    } else if pct < 85.0 {
        "\x1b[33m"
    } else {
        "\x1b[31m"
    };
    format!(
        "{color}\u{2595}{}{}\u{258f}\x1b[0m",
        "\u{2588}".repeat(filled),
        "\u{2591}".repeat(BAR_WIDTH - filled)
    )
}

fn repo_name(input: &StatusInput) -> String {
    if let Some(repo) = &input.workspace.repo {
        if !repo.name.is_empty() {
            return repo.name.clone();
        }
    }
    let dir = if !input.workspace.current_dir.is_empty() {
        &input.workspace.current_dir
    } else {
        &input.cwd
    };
    dir.rsplit('/').find(|s| !s.is_empty()).unwrap_or("?").to_string()
}

pub fn render(input: &StatusInput, ralph: Option<(usize, usize)>) -> String {
    let mut parts = vec![format!("[APOHARA] {}", repo_name(input))];
    if let Some((done, total)) = ralph {
        if total > 0 {
            parts.push(format!("ralph {done}/{total}"));
        }
    }
    let pct = input.context_window.used_percentage.unwrap_or(0.0);
    parts.push(format!("ctx {}{}%", context_bar(pct), pct.round() as i64));
    parts.push(format!("${:.2}", input.cost.total_cost_usd));
    if !input.model.display_name.is_empty() {
        parts.push(input.model.display_name.clone());
    }
    parts.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> StatusInput {
        serde_json::from_str(
            r#"{
                "model":{"display_name":"Opus"},
                "workspace":{"repo":{"name":"claude-code"},"current_dir":"/x/claude-code"},
                "cost":{"total_cost_usd":0.12},
                "context_window":{"used_percentage":42}
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn test_render_full() {
        let s = render(&sample(), Some((3, 8)));
        assert!(s.contains("[APOHARA] claude-code"), "got: {s}");
        assert!(s.contains("ralph 3/8"));
        assert!(s.contains("42%"));
        assert!(s.contains("$0.12"));
        assert!(s.contains("Opus"));
    }

    #[test]
    fn test_render_no_ralph() {
        let s = render(&sample(), None);
        assert!(!s.contains("ralph"), "got: {s}");
    }

    #[test]
    fn test_render_null_pct() {
        let mut i = sample();
        i.context_window.used_percentage = None;
        assert!(render(&i, None).contains("0%"));
    }

    #[test]
    fn test_repo_name_fallback() {
        let i: StatusInput =
            serde_json::from_str(r#"{"workspace":{"current_dir":"/home/p/myproj"}}"#).unwrap();
        assert_eq!(repo_name(&i), "myproj");
    }

    #[test]
    fn test_context_bar_colors() {
        assert!(context_bar(10.0).contains("\x1b[32m"));
        assert!(context_bar(70.0).contains("\x1b[33m"));
        assert!(context_bar(90.0).contains("\x1b[31m"));
    }

    #[test]
    fn test_context_bar_fill() {
        assert_eq!(context_bar(50.0).matches('\u{2588}').count(), 3);
    }

    #[test]
    fn test_parse_with_unknown_fields() {
        let i: StatusInput =
            serde_json::from_str(r#"{"version":"2.1","unknown_field":123,"model":{"display_name":"Haiku"}}"#)
                .unwrap();
        assert_eq!(i.model.display_name, "Haiku");
    }

    #[test]
    fn test_parse_empty_object() {
        let i: StatusInput = serde_json::from_str("{}").unwrap();
        assert_eq!(i.model.display_name, "");
    }
}
```

- [ ] **Step 2: Declarar el módulo en `src/lib.rs`**

Añadir junto a los otros `pub mod`:

```rust
pub mod statusline;
```

- [ ] **Step 3: Correr los tests**

Run: `cargo test --lib statusline`
Expected: PASS — 8 tests.

- [ ] **Step 4: Commit**

```bash
git add src/statusline.rs src/lib.rs
git commit -m "feat(statusline): parsing del stdin + render puro" \
  -m "StatusInput (serde, todo opcional, tolerante a campos extra), render() arma [APOHARA] repo | ralph N/M | ctx <bar>X% | \$cost | model; context_bar colorea por umbral (verde/amarillo/rojo) usando context_window.used_percentage; repo_name con fallback a basename." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 2: Subcomando `apohara statusline`

**Files:**
- Modify: `src/main.rs`

- [ ] **Step 1: Añadir el subcomando y su despacho**

Añadir al enum `Commands` (después de `Status`):

```rust
    /// Renderiza la statusline de Claude Code (lee el JSON por stdin)
    Statusline,
```

Despacharlo en el primer `match &cli.command` (junto a Version/Hook/Call/Status/Ralph):

```rust
        Commands::Statusline => {
            return run_statusline();
        }
```

Añadirlo al arm `unreachable!()` del segundo match:

```rust
        Commands::Version
        | Commands::Hook { .. }
        | Commands::Call { .. }
        | Commands::Status
        | Commands::Ralph { .. }
        | Commands::Statusline => unreachable!(),
```

- [ ] **Step 2: Añadir `run_statusline` (al final de `src/main.rs`)**

```rust
/// Lee el JSON del statusLine por stdin y dibuja la barra. Siempre exit 0 (fail-safe).
fn run_statusline() -> ExitCode {
    use apohara_lib::ralph::{ralph_state_path, RalphState};
    use apohara_lib::statusline::{render, StatusInput};
    use std::io::Read;
    let mut stdin = String::new();
    let _ = std::io::stdin().read_to_string(&mut stdin);
    let input: StatusInput = serde_json::from_str(&stdin).unwrap_or_default();
    let base = if input.cwd.is_empty() { ".".to_string() } else { input.cwd.clone() };
    let ralph = RalphState::load_at(&ralph_state_path(std::path::Path::new(&base))).map(|s| s.progress());
    println!("{}", render(&input, ralph));
    ExitCode::SUCCESS
}
```

- [ ] **Step 3: Build + verificación manual**

Run: `cargo build 2>&1 | grep "warning:" || echo "sin warnings"`
Expected: sin warnings.

```bash
BIN="$PWD/target/debug/apohara"   # ruta absoluta (la usamos también dentro de un subshell con cd)
echo '{"model":{"display_name":"Opus"},"workspace":{"repo":{"name":"apohara"}},"cost":{"total_cost_usd":0.12},"context_window":{"used_percentage":42}}' | "$BIN" statusline
```
Expected (sin run RALPH): `[APOHARA] apohara | ctx ▕███░░▏42% | $0.12 | Opus` (con colores ANSI).

```bash
echo 'esto no es json' | "$BIN" statusline; echo "exit=$?"
```
Expected: `[APOHARA] ? | ctx ▕░░░░░░▏0% | $0.00` y `exit=0` (fail-safe).

```bash
# con run RALPH en un dir temporal
T=$(mktemp -d); printf '# p\n- [ ] a\n- [ ] b\n- [x] c\n' > "$T/plan.md"
( cd "$T" && "$BIN" ralph start "$T/plan.md" >/dev/null )
echo '{"cwd":"'"$T"'","context_window":{"used_percentage":50}}' | "$BIN" statusline
rm -rf "$T"
```
Expected: la línea incluye `ralph 1/3` (1 done de 3) y `50%`.

- [ ] **Step 4: Commit**

```bash
git add src/main.rs
git commit -m "feat(cli): subcomando apohara statusline (fail-safe)" \
  -m "Lee el JSON del statusLine por stdin, lee el progreso RALPH de .apohara/ralph-state.json (cwd del JSON), renderiza y sale 0 siempre. stdin invalido -> StatusInput default -> linea minima." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 3: Cablear settings.json + eliminar .mjs + docs

**Files:**
- Modify: `install.sh`
- Delete: `hud/apohara-hud.mjs`
- Modify: `docs/HUD.md` (reescritura)

- [ ] **Step 1: Añadir el cableado de settings.json a `install.sh`**

Tras la línea `chmod 755 bin/apohara` (añadida en R2), insertar:

```sh
    # Cablear la statusline en ~/.claude/settings.json (con backup)
    SETTINGS="$HOME/.claude/settings.json"
    BIN_ABS="$HOME/.apohara/bin/apohara"
    if command -v jq >/dev/null 2>&1; then
        mkdir -p "$HOME/.claude"
        [ -f "$SETTINGS" ] || echo '{}' > "$SETTINGS"
        cp "$SETTINGS" "$SETTINGS.bak-$(date +%Y%m%d%H%M%S)"
        jq --arg cmd "$BIN_ABS statusline" \
           '.statusLine = {type:"command", command:$cmd, padding:0}' \
           "$SETTINGS" > "$SETTINGS.tmp" && mv "$SETTINGS.tmp" "$SETTINGS"
        echo "statusLine cableado en $SETTINGS (backup .bak-*)"
    else
        echo "jq no encontrado; añadi manualmente: statusLine.command = \"$BIN_ABS statusline\""
    fi
```

- [ ] **Step 2: Verificar el jq-merge contra un settings de prueba**

```bash
T=$(mktemp -d)
echo '{"theme":"dark","statusLine":{"type":"command","command":"node viejo.mjs"}}' > "$T/settings.json"
SETTINGS="$T/settings.json"; BIN_ABS="/home/x/.apohara/bin/apohara"
cp "$SETTINGS" "$SETTINGS.bak-test"
jq --arg cmd "$BIN_ABS statusline" '.statusLine = {type:"command", command:$cmd, padding:0}' "$SETTINGS" > "$SETTINGS.tmp" && mv "$SETTINGS.tmp" "$SETTINGS"
echo "--- resultado ---"; cat "$SETTINGS"
rm -rf "$T"
```
Expected: `theme:"dark"` preservado, `statusLine.command` ahora `/home/x/.apohara/bin/apohara statusline`, y existe el `.bak-test`.

- [ ] **Step 3: Eliminar `hud/apohara-hud.mjs`**

```bash
git rm hud/apohara-hud.mjs
```

- [ ] **Step 4: Reescribir `docs/HUD.md`**

Reemplazar TODO el contenido de `docs/HUD.md` por:

```markdown
# HUD — Statusline de APOHARA

El HUD es la statusline de Claude Code, renderizada por el subcomando Rust `apohara statusline`.
Lee por stdin el JSON que Claude Code pasa a los comandos de statusLine y dibuja una línea.

## Formato

```
[APOHARA] <repo> | ralph <done>/<total> | ctx <barra><pct>% | $<costo> | <modelo>
```

Ejemplo: `[APOHARA] apohara | ralph 3/8 | ctx ▕███░░▏42% | $0.12 | Opus`

- El segmento `ralph N/M` aparece solo si hay un run RALPH activo (`.apohara/ralph-state.json`).
- La barra de contexto se colorea: verde (<60%), amarillo (<85%), rojo (≥85%).

## Fuentes de datos

| Segmento | Origen |
|----------|--------|
| repo | `workspace.repo.name` del stdin (fallback: basename de `workspace.current_dir`) |
| ralph N/M | `.apohara/ralph-state.json` (ver RALPH mode) |
| ctx % | `context_window.used_percentage` del stdin (input-only; coincide con la barra nativa) |
| costo | `cost.total_cost_usd` del stdin |
| modelo | `model.display_name` del stdin |

## Instalación

`install.sh` cablea la statusline en `~/.claude/settings.json` (con backup `.bak-<ts>`):

```json
{
  "statusLine": {
    "type": "command",
    "command": "~/.apohara/bin/apohara statusline",
    "padding": 0
  }
}
```

(El `command` usa la ruta absoluta resuelta; la statusLine no es un componente de plugin, así que va en
los settings del usuario, no en el plugin.)

## Notas

- El statusline siempre sale con código 0 (fail-safe): un stdin inválido produce una línea mínima `[APOHARA]`.
- Se invoca tras cada mensaje del asistente, `/compact`, cambio de permission mode o toggle de vim
  (debounce 300ms). Es un binario Rust → arranque rápido, sin penalización de Node.
```

- [ ] **Step 5: Build + tests + commit**

Run: `cargo build 2>&1 | grep "warning:" || echo "sin warnings"`
Expected: sin warnings.

```bash
git add install.sh docs/HUD.md
git rm --cached --ignore-unmatch hud/apohara-hud.mjs
git commit -m "feat(statusline): cablear settings.json; eliminar apohara-hud.mjs" \
  -m "install.sh actualiza statusLine en ~/.claude/settings.json al binario Rust (jq merge + backup .bak-<ts>). Elimina el HUD .mjs roto (lee stdin ahora, no state stale) y reescribe docs/HUD.md acorde a la implementacion real." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Verificación final (no requiere commit)

- [ ] **Suite completa:** `cargo test` → todos en verde (los previos + statusline(8) nuevos).
- [ ] **Clippy:** `cargo clippy 2>&1 | grep "warning:" || echo "sin warnings"` → sin warnings.
- [ ] **Smoke release:** `cargo build --release && ./target/release/apohara version` → `apohara 1.0.0`.
- [ ] **Smoke statusline release:** `echo '{"context_window":{"used_percentage":42},"model":{"display_name":"Opus"}}' | ./target/release/apohara statusline` → línea `[APOHARA] ... 42% ... Opus`.

---

## Cobertura del spec (self-review)

| Requisito spec | Task |
|----------------|------|
| §2.1 build/clippy/test limpios | Verificación final |
| §2.2 render formato | T1 |
| §2.3 sin ralph omite segmento; null→0% | T1 |
| §2.4 stdin malformado → mínimo, exit 0 | T2 |
| §2.5 context_bar colores | T1 |
| §2.6 install.sh cablea settings.json + backup | T3 |
| §2.7 .mjs eliminado; docs reescrito | T3 |
| §5.1 statusline.rs | T1 |
| §5.2 main subcommand | T2 |
| §5.3 install.sh jq merge | T3 |
| §5.4 limpieza (.mjs + docs) | T3 |
| §7 casos de test | T1 |
