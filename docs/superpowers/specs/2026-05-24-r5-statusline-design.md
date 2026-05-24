# R5 — Statusline (HUD) en Rust

> **Fecha:** 2026-05-24 · **Fase:** R5 del roadmap Rust-real (última) · **Estado:** diseño aprobado

## 1. Contexto y problema

El HUD actual (`hud/apohara-hud.mjs`) está roto (auditoría inicial): lee un `state.json` stale en vez del
JSON que Claude Code pasa por **stdin**, tiene `FRAMEWORK_DIR` hardcodeado a `/home/thelinconx/...`,
`getContextBar` con 3 ramas idénticas (código muerto), y no está cableado correctamente. `docs/HUD.md`
es aspiracional (describe variables que no existen: agents, todos, schema anidado).

R5 reemplaza el `.mjs` por un subcomando Rust `apohara statusline` que lee el JSON real del `statusLine`
por stdin y dibuja la barra, y lo cablea en `~/.claude/settings.json`.

Contrato `statusLine` (doc, verificado): config en `~/.claude/settings.json` (`{"statusLine":{"type":"command","command":"<ruta-abs>","padding":0}}`;
**no** es componente de plugin, `${CLAUDE_PLUGIN_ROOT}` no aplica → ruta absoluta). stdin = un objeto JSON
snake_case con `model.display_name`, `workspace.{current_dir,repo.name}`, `cost.total_cost_usd`,
**`context_window.used_percentage`** (ya calculado, input-only; puede ser `null`). Output: multi-línea,
ANSI OK, a stdout, mantener corto. Se invoca tras cada mensaje del asistente / `/compact` / cambio de
permission mode / toggle vim, con debounce 300ms y cancelación de la ejecución en vuelo → conviene un
binario rápido.

## 2. Objetivo y criterios de éxito

Subcomando `apohara statusline` que renderiza la barra desde stdin + estado RALPH, cableado en settings.

**Criterios de éxito verificables:**

1. `cargo build`/`clippy` sin warnings nuevos; `cargo test` en verde.
2. `render` (función pura) produce `[APOHARA] <repo> | ralph N/M | ctx <bar>X% | $cost | <model>`.
3. Sin run RALPH → se omite el segmento `ralph`. `used_percentage` `null` → `0%`.
4. `echo '<json statusline>' | apohara statusline` imprime la línea; stdin malformado → `[APOHARA]` mínimo, exit 0.
5. `context_bar` colorea por umbral (verde <60, amarillo <85, rojo ≥85).
6. `install.sh` actualiza `statusLine` en `~/.claude/settings.json` al binario, con backup `.bak-<ts>`, preservando el resto.
7. `hud/apohara-hud.mjs` eliminado; `docs/HUD.md` reescrito acorde a la realidad.

## 3. Decisiones de diseño

| # | Decisión | Elegido |
|---|----------|---------|
| D1 | Lenguaje | **Subcomando Rust** `apohara statusline` (reemplaza el `.mjs`). Sin dependencia de Node en el hot-path. |
| D2 | Formato | **Pure-stdin + ralph, sin git**: `[APOHARA] <repo> | ralph N/M | ctx <bar>X% | $cost | <model>`. Barra coloreada. |
| D3 | Wiring | **`install.sh` auto-cablea** `~/.claude/settings.json` (jq merge + backup `.bak-<ts>`). |
| D4 | Fail-safe | `statusline` **siempre exit 0**; stdin inválido → línea mínima `[APOHARA]`. |
| D5 | Limpieza | Eliminar `hud/apohara-hud.mjs`; reescribir `docs/HUD.md`. |
| D6 | Branch git | **Fuera** (no subprocess; pure-stdin). |

## 4. Arquitectura y flujo de datos

```
Claude Code (cada mensaje/compact/permission/vim, debounce 300ms)
  → apohara statusline    (stdin: JSON statusLine snake_case)
       → parse StatusInput (fail-safe: error → [APOHARA] mínimo)
       → leer <cwd>/.apohara/ralph-state.json (R4) → Option<(done,total)>
       → render(input, ralph) → String
       → println!  (exit 0 siempre)
```

`render` y `context_bar` son **puras** (testeables sin IO). `main` hace el IO (stdin, ralph file, print).

## 5. Diseño de componentes

### 5.1 `src/statusline.rs` — parsing + render

```rust
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct StatusInput {
    #[serde(default)] pub cwd: String,
    #[serde(default)] pub model: ModelInfo,
    #[serde(default)] pub workspace: Workspace,
    #[serde(default)] pub cost: Cost,
    #[serde(default)] pub context_window: ContextWindow,
}
#[derive(Debug, Default, Deserialize)]
pub struct ModelInfo { #[serde(default)] pub display_name: String }
#[derive(Debug, Default, Deserialize)]
pub struct Workspace { #[serde(default)] pub current_dir: String, #[serde(default)] pub repo: Option<Repo> }
#[derive(Debug, Default, Deserialize)]
pub struct Repo { #[serde(default)] pub name: String }
#[derive(Debug, Default, Deserialize)]
pub struct Cost { #[serde(default)] pub total_cost_usd: f64 }
#[derive(Debug, Default, Deserialize)]
pub struct ContextWindow { #[serde(default)] pub used_percentage: Option<f64> }

pub fn render(input: &StatusInput, ralph: Option<(usize, usize)>) -> String;
fn context_bar(pct: f64) -> String;   // 6 celdas, ANSI por umbral
fn repo_name(input: &StatusInput) -> String;  // workspace.repo.name | basename(current_dir|cwd) | "?"
```

- `render`: arma segmentos `[APOHARA] <repo>`, `ralph N/M` (solo si `Some((d,t))` con `t>0`), `ctx <bar>X%`
  (`pct = used_percentage.unwrap_or(0.0)`, redondeado), `$<cost:.2>`, `<model.display_name>` (si no vacío);
  une con ` | `.
- `context_bar`: `filled = round(pct/100*6)`; `▕` + `█`*filled + `░`*(6-filled) + `▏`, envuelto en color
  ANSI: `\x1b[32m`/`\x1b[33m`/`\x1b[31m` según `<60`/`<85`/`>=85`, con `\x1b[0m` al final.
- `repo_name`: `workspace.repo.name` si no vacío; si no, basename de `workspace.current_dir` (o `cwd`);
  si todo vacío, `"?"`.

### 5.2 `src/main.rs` — subcomando `statusline`

```rust
Statusline,   // en Commands
```
Despachar en el primer `match &cli.command` (no necesita config), `return run_statusline()`:
```rust
fn run_statusline() -> ExitCode {
    use std::io::Read;
    let mut stdin = String::new();
    let _ = std::io::stdin().read_to_string(&mut stdin);
    let input: StatusInput = serde_json::from_str(&stdin).unwrap_or_default(); // fail-safe
    let base = if input.cwd.is_empty() { ".".to_string() } else { input.cwd.clone() };
    let ralph = RalphState::load_at(&ralph_state_path(Path::new(&base))).map(|s| s.progress());
    println!("{}", apohara_lib::statusline::render(&input, ralph));
    ExitCode::SUCCESS
}
```
Añadir `Statusline` al arm `unreachable!()` del segundo match. `lib.rs`: `pub mod statusline;`.

### 5.3 `install.sh` — cablear `~/.claude/settings.json`

Tras copiar el binario a `$BIN_DIR` (`~/.apohara/bin/apohara`), si existe `jq`:
```sh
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
  echo "jq no encontrado; añadí manualmente statusLine -> $BIN_ABS statusline"
fi
```

### 5.4 Limpieza

- `git rm hud/apohara-hud.mjs`.
- Reescribir `docs/HUD.md`: binario Rust, campos reales del stdin (`context_window.used_percentage`,
  `cost.total_cost_usd`, `model.display_name`, `workspace.repo.name`), el formato real, el wiring vía
  `install.sh`/settings.json, y que el segmento `ralph` sale de `.apohara/ralph-state.json`.

## 6. Fuera de alcance (YAGNI)

- ❌ Branch git (D6).
- ❌ tokens/lines/agents/todos en la línea (no en el formato elegido).
- ❌ `subagentStatusLine` (componente de plugin aparte).
- ❌ Caché de git por `session_id` (no hay subprocess).
- ❌ `~/.apohara/state.json` (de R2) queda write-only; nada lo lee tras R5 (no se tocan los hooks de R2).

## 7. Testing

| Caso | Esperado |
|------|----------|
| `render` con repo+ralph+pct+cost+model | contiene `[APOHARA]`, `ralph 3/8`, `42%`, `$0.12`, `Opus` |
| `render` sin ralph (`None`) | no contiene `ralph` |
| `render` con `used_percentage=None` | `0%` |
| `render` repo vacío | usa basename de current_dir |
| `context_bar` <60 / <85 / >=85 | código de color verde / amarillo / rojo |
| `context_bar` llenado | nº de `█` proporcional al pct |
| `StatusInput` parsea JSON real (con campos extra) | OK, ignora desconocidos |
| `StatusInput` desde `{}` | defaults, no panic |

Manual: `echo '{"model":{"display_name":"Opus"},"workspace":{"repo":{"name":"apohara"}},"cost":{"total_cost_usd":0.12},"context_window":{"used_percentage":42}}' | apohara statusline`; y con un `~/.apohara/ralph-state.json` presente para ver el segmento ralph. Verificar el jq-merge contra un settings de prueba (con backup).

## 8. Criterios de aceptación

Los 7 de §2, más: suite de tests de §7 en verde, `cargo clippy` sin warnings nuevos, el `.mjs` eliminado
y `docs/HUD.md` consistente con la implementación. La barra usa `used_percentage` tal cual lo da Claude
Code (input-only), así coincide con la barra nativa.
