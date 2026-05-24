# R2 — Hooks en Rust vía stdin

> **Fecha:** 2026-05-24 · **Fase:** R2 del roadmap Rust-real · **Estado:** diseño aprobado

## 1. Contexto y problema

Los hooks actuales son 4 shell scripts (`session-start`, `pre-tool-call`, `post-tool-call`,
`notification`) **duplicados** en `hooks/` (raíz) y `.claude-plugin/hooks/`. Problemas:

- Leen argumentos posicionales (`$1`, `$2`), pero **Claude Code pasa un JSON por stdin** → los
  scripts nunca reciben los datos reales del evento.
- `pre-tool-call.sh` solo loguea un WARNING y hace `exit 0` — **nunca bloquea**; y revisa el
  *nombre* del tool, no el comando.
- `hooks.json` solo cablea `SessionStart` + `PostToolUse` (faltan PreToolUse y Notification).
- No invocan el binario Rust (la promesa "<5ms" de `ANALYSIS.md` no existe).

R2 reemplaza los scripts por `apohara hook <evento>`, que lee el JSON de stdin, ejecuta la lógica
y responde según el contrato de Claude Code.

## 2. Objetivo y criterios de éxito

Implementar `apohara hook <evento>` para los 4 eventos, cablear `hooks.json` al binario y eliminar
los shell scripts.

**Criterios de éxito verificables:**

1. `cargo build`/`clippy` sin warnings nuevos; `cargo test` en verde.
2. `echo '<json válido>' | apohara hook session-start` emite `additionalContext` con repo/branch y sale 0.
3. `echo '<Bash rm -rf />' | apohara hook pre-tool` emite `permissionDecision:"deny"` con razón, exit 0.
4. `echo '<Bash seguro>' | apohara hook pre-tool` no emite output de denegación, exit 0.
5. Un patrón en `[hooks.pre_tool].deny` de apohara.toml deniega un comando que la lista built-in no cubre.
6. `apohara hook post-tool` incrementa `toolCalls` en `~/.apohara/state.json`.
7. `apohara hook notification` invoca `notify-send` (o fallback a log si no existe).
8. **Fail-safe:** stdin malformado / config ausente → exit 0 sin romper nada (no-op).
9. `hooks.json` referencia `${CLAUDE_PLUGIN_ROOT}/bin/apohara`; los 8 shell scripts eliminados.

## 3. Decisiones de diseño

| # | Decisión | Elegido |
|---|----------|---------|
| D1 | Eventos cubiertos | Los **4**: session-start, pre-tool, post-tool, notification. |
| D2 | Política pre-tool | **Bloquea** (deny) + **configurable** vía `[hooks.pre_tool].deny` en apohara.toml, sobre una lista built-in. |
| D3 | Matching de deny | **Regex** contra el comando Bash completo (built-in anclados + patrones de usuario). Crate `regex` (comparte `regex-automata`/`regex-syntax` ya presentes vía tracing-subscriber → costo incremental bajo). |
| D4 | Ubicación del binario | `${CLAUDE_PLUGIN_ROOT}/bin/apohara` (exec-form); `install.sh` copia el binario a `bin/` del plugin. |
| D5 | Notification | `notify-send "APOHARA" "<message>"`; fallback a `~/.apohara/notifications.log` si no existe. |
| D6 | Fail-safe | `apohara hook` **siempre exit 0** ante error interno (no-op). Única "negativa": deny deliberado de pre-tool (JSON, exit 0). |
| D7 | Shell scripts | **Eliminar** los 8 (`hooks/*.sh` + `.claude-plugin/hooks/*.sh`) — reemplazados. (Aprobado por el usuario.) |
| D8 | Estado | `~/.apohara/state.json`, escritura atómica (tmp + rename). Sin locking pesado. |

## 4. Arquitectura y flujo de datos

```
hooks.json → ${CLAUDE_PLUGIN_ROOT}/bin/apohara hook <evento>   (stdin = JSON snake_case)
  → leer stdin
  → parsear (serde) ───────────────── error → no-op, exit 0 (D6)
  → cargar config ─── ausente/inválida → Config::default() (D6)
  → run(evento, input, &config)
       · session-start → state.json {repo,branch} + additionalContext
       · pre-tool      → evalúa deny → Some(deny JSON) | None
       · post-tool     → state.json toolCalls += 1
       · notification  → notify-send | log
  → si devuelve String no vacío → stdout; exit 0 siempre
```

Dos capas: **lib** (`hooks::run` puro sobre input parseado + config, con efectos de estado
encapsulados en `hooks::state`) y **bin** (lee stdin, captura errores → fail-safe, imprime, exit 0).

## 5. Diseño de componentes

### 5.1 CLI (`src/main.rs`)

Nuevo subcomando:

```rust
Hook { event: String },   // apohara hook <event>;  event ∈ session-start|pre-tool|post-tool|notification
```

Handler:
```
fn run_hook(event: &str) -> ExitCode {
    let stdin = leer todo stdin;                       // io::read_to_string
    let cfg = resolve_and_load(None).unwrap_or_default(); // fail-safe → default
    match apohara_lib::hooks::run(event, &stdin, &cfg) {
        Ok(Some(out)) => println!("{out}"),
        Ok(None) => {}
        Err(_) => {}                                   // fail-safe: no romper sesión
    }
    ExitCode::SUCCESS                                  // SIEMPRE 0 (D6)
}
```
`Config` necesita `impl Default` (derivable encadenando los `Default` de sus campos; `FrameworkConfig` ya tiene `Default` de R1).

### 5.2 Módulo `src/hooks/` (rework completo)

Se eliminan los tipos stub (`ToolCall`, `ToolResult`, `Notification`, `NotificationLevel`,
`PreToolHook`, etc.). Nueva estructura:

- **`hooks/input.rs`** — structs serde para stdin (solo los campos usados; snake_case = default):
  ```rust
  #[derive(Deserialize)] pub struct SessionStartInput { #[serde(default)] pub source: String, #[serde(default)] pub cwd: String }
  #[derive(Deserialize)] pub struct PreToolInput  { pub tool_name: String, #[serde(default)] pub tool_input: serde_json::Value }
  #[derive(Deserialize)] pub struct PostToolInput { #[serde(default)] pub tool_name: String }
  #[derive(Deserialize)] pub struct NotificationInput { #[serde(default)] pub message: String }
  ```
- **`hooks/output.rs`** — structs de respuesta, camelCase:
  ```rust
  #[derive(Serialize)] #[serde(rename_all = "camelCase")]
  pub struct PreToolOutput { pub hook_specific_output: PreToolSpecific }
  #[derive(Serialize)] #[serde(rename_all = "camelCase")]
  pub struct PreToolSpecific {
      pub hook_event_name: String,                    // "PreToolUse"
      pub permission_decision: String,                // "deny"
      pub permission_decision_reason: String,
  }
  #[derive(Serialize)] #[serde(rename_all = "camelCase")]
  pub struct SessionStartOutput { pub hook_specific_output: SessionStartSpecific }
  #[derive(Serialize)] #[serde(rename_all = "camelCase")]
  pub struct SessionStartSpecific {
      pub hook_event_name: String,                    // "SessionStart"
      pub additional_context: String,
  }
  ```
  > **Importante:** pre-tool solo emite output cuando **deniega**. Si el comando es seguro, devuelve
  > `None` (no imprime nada) — emitir `permissionDecision:"allow"` saltearía el prompt normal de
  > permisos, lo que NO queremos.
- **`hooks/state.rs`** — estado:
  ```rust
  pub fn state_path() -> PathBuf;                      // $HOME/.apohara/state.json (default si HOME falta: ./.apohara/...)
  pub fn load_or_default() -> serde_json::Value;       // lee; si falta/corrupto → DEFAULT_STATE
  pub fn write_atomic(v: &serde_json::Value) -> io::Result<()>;  // a state.json.tmp + rename
  pub fn update<F: FnOnce(&mut serde_json::Value)>(f: F) -> io::Result<()>; // load→mutate→write_atomic
  ```
  `DEFAULT_STATE` = el JSON de 11 campos actual (repo, branch, contextUsed=0, contextLimit=200000,
  tokensUsed=0, cost=0, ralphProgress="0/10", activeAgents=0, todosComplete=0, todosTotal=0, toolCalls=0).
  Se usa `serde_json::Value` (no struct tipada) para preservar campos que R2 no toca.
- **`hooks/session_start.rs`** — `pub fn handle(input, ) -> Option<String>`: detecta repo/branch
  (`git -C <cwd> rev-parse --show-toplevel` → basename; `--abbrev-ref HEAD`; si falla → "unknown"),
  `state::update` con repo/branch, devuelve `Some(SessionStartOutput JSON)` con
  `additional_context = "APOHARA: repo=<r> branch=<b>"`.
- **`hooks/pre_tool.rs`** — `pub fn handle(input, cfg) -> Option<String>`:
  - si `tool_name != "Bash"` → `None`.
  - extrae `tool_input["command"].as_str()`.
  - compila deny patterns = built-in ∪ `cfg.hooks.pre_tool.deny`; si alguna matchea → `Some(deny JSON)`
    con razón `"APOHARA bloqueó un comando peligroso: <patrón>"`. Si no → `None`.
  - patrones inválidos en config se ignoran (no rompen).
- **`hooks/post_tool.rs`** — `pub fn handle(input) -> Option<String>`: `state::update` incrementando
  `toolCalls`; devuelve `None`.
- **`hooks/notification.rs`** — `pub fn handle(input) -> Option<String>`: `Command::new("notify-send").arg("APOHARA").arg(&input.message)`;
  si el spawn falla → append a `~/.apohara/notifications.log`; devuelve `None`.
- **`hooks/mod.rs`** — `pub fn run(event: &str, stdin: &str, cfg: &Config) -> Result<Option<String>, HookError>`:
  matchea `event`, parsea el stdin al input correspondiente, delega al `handle`. Evento desconocido → `Err`.
  `HookError` = enum mínimo (`UnknownEvent(String)`, `Parse(serde_json::Error)`) con `Display`; el
  binario lo ignora (fail-safe D6), existe para tests y claridad.

### 5.3 Built-in deny patterns (regex, comando Bash completo)

Lista conservadora y anclada (el plan fija las regex exactas con tests que verifican que matchean lo
peligroso y **no** lo seguro, p.ej. `rm -rf /tmp/x` NO debe matchear):

- `rm` recursivo-forzado sobre `/`, `/*`, `~`, `$HOME` (formas `-rf` y `-fr`).
- Fork bomb `:(){ :|:& };:`.
- `mkfs` (formateo de filesystem).
- `dd ... of=/dev/sdX` (escritura a dispositivo de bloque).
- Redirección `> /dev/sdX`.

### 5.4 Config (extiende R1)

```rust
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HooksConfig { #[serde(default)] pub pre_tool: PreToolConfig }
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PreToolConfig { #[serde(default)] pub deny: Vec<String> }
// Config gana: #[serde(default)] pub hooks: HooksConfig
```
TOML:
```toml
[hooks.pre_tool]
deny = ["patrón-regex-extra"]
```

### 5.5 Wiring (`hooks.json`) e instalación

`hooks.json` (la config de hooks del plugin) registra los 4 eventos en exec-form:
```json
{ "type": "command", "command": "${CLAUDE_PLUGIN_ROOT}/bin/apohara", "args": ["hook", "<evento>"], "timeout": 10 }
```
matchers: `SessionStart`→`*`, `PreToolUse`→`Bash` (solo Bash, optimiza), `PostToolUse`→`*`, `Notification`→`*`.

`install.sh` copia el binario compilado a `<plugin_root>/bin/apohara` (además de `~/.apohara/bin`).

> **Caveat a resolver en el plan:** confirmar a qué resuelve `$CLAUDE_PLUGIN_ROOT` (raíz del repo vs
> `.claude-plugin/`) y dónde lee Claude Code la config de hooks del plugin (`hooks.json` actual está
> en `.claude-plugin/hooks.json`). El plan verifica esto antes de cablear.

### 5.6 Dependencias

Añadir a `Cargo.toml`: `regex` (sus dependencias `regex-automata`/`regex-syntax` ya están en el árbol
vía tracing-subscriber, así que el costo incremental de compilación es bajo). `serde_json` (ya
declarada) pasa a usarse de verdad.

## 6. Fuera de alcance (YAGNI)

- ❌ Política sobre Write/Edit a `.env`/paths sensibles (pre-tool solo Bash en R2).
- ❌ Eventos `PostToolUseFailure`, `Stop`, `SubagentStop`, `UserPromptSubmit`.
- ❌ Reconciliar dónde lee el HUD `state.json` (lee repo-local; R5).
- ❌ Locking con dep externa: los tools corren secuencialmente en una sesión; el rename atómico evita
  corrupción. Se documenta la limitación (posible pérdida de un incremento en concurrencia rara).
- ❌ Campos de estado que los hooks no pueden conocer (contextUsed/tokensUsed/cost) — quedan en su valor.

## 7. Testing

Unit (en los módulos de `hooks/`):

| Caso | Esperado |
|------|----------|
| Parse stdin de cada evento | structs con campos correctos |
| Serialización PreToolOutput | JSON con `hookSpecificOutput.permissionDecision="deny"` (camelCase) |
| Serialización SessionStartOutput | JSON con `hookSpecificOutput.additionalContext` |
| pre_tool: `rm -rf /` | `Some` con deny |
| pre_tool: `rm -rf /tmp/x` (seguro) | `None` |
| pre_tool: fork bomb / mkfs / dd of=/dev/sda | `Some` deny |
| pre_tool: patrón extra de config | `Some` deny |
| pre_tool: tool no-Bash (Read) | `None` |
| pre_tool: regex de config inválida | se ignora, no panic |
| state: archivo ausente | `load_or_default` → DEFAULT_STATE |
| state: corrupto | `load_or_default` → DEFAULT_STATE |
| state: update toolCalls | incrementa y persiste; otros campos intactos |
| run: evento desconocido | `Err` |
| run: stdin malformado | `Err` (el bin lo traga → exit 0) |

Manual: `echo '<json>' | apohara hook <evento>` para los 4, verificando stdout y exit 0.

## 8. Criterios de aceptación

Los 9 de §2, más: suite de tests de §7 en verde, `cargo clippy` sin warnings nuevos de `hooks/`,
`main.rs` ni `config.rs`. Las warnings preexistentes (`memory.rs`, `filesystem.rs`) quedan fuera de
alcance salvo que el rework de `hooks/` las toque incidentalmente.
