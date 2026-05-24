# R1 — Carga, validación y expansión de configuración

> **Fecha:** 2026-05-24 · **Fase:** R1 del roadmap Rust-real · **Estado:** diseño aprobado

## 1. Contexto y problema

El binario `apohara` tiene cuatro subcomandos (`daemon`, `run`, `shell`, `plan`) que solo
imprimen `println!` + `// TODO`. Además `main.rs` **no enlaza con `apohara_lib`**: toda la
librería es código muerto desde el binario, y `load_config()` nunca se invoca.

El `config.rs` actual hace parsing manual con `toml::Value` + `unwrap_or` defaults, por lo que:

- Nunca rechaza una config malformada (un MCP sin `command` queda con `""` en silencio).
- No expande `${VAR}` — las API keys (`${BRAVE_API_KEY}`, etc.) se pasarían literales.
- `apohara.schema.json` existe pero no se usa.

R1 convierte el binario de "decorativo" a "carga, valida y expande su config de verdad".

## 2. Objetivo y criterios de éxito

Hacer que `apohara` cargue, valide y expanda `apohara.toml`, cablear `main.rs → apohara_lib`,
añadir `apohara check`, y reemplazar los `println!` engañosos por mensajes honestos.

**Criterios de éxito verificables:**

1. `cargo build` y `cargo clippy` sin warnings nuevos; `cargo test` en verde.
2. `apohara check --config <válido>` imprime un resumen y sale con código 0.
3. `apohara check --config <toml inválido>` escribe el error en stderr y sale con código ≠ 0.
4. Un MCP sin `command` (campo requerido) produce un error de validación (no `""` silencioso).
5. `${VAR}` se expande cuando la variable existe; falta en MCP **habilitado** → error que nombra
   la variable y el servidor; falta en MCP **deshabilitado** → carga OK.
6. `apohara daemon|run|shell|plan` con config válida imprime `config OK ... no implementado aún (R2+)`.
7. `main.rs` referencia `apohara_lib`.

## 3. Decisiones de diseño

| # | Decisión | Elegido |
|---|----------|---------|
| D1 | Estrategia de validación | **Serde-nativo**: `#[derive(Deserialize)]` + `toml::from_str::<Config>()`. Se elimina el parser manual. `apohara.schema.json` queda para el editor/tooling externo, no en runtime. Sin deps nuevas. |
| D2 | Variable `${VAR}` faltante | **Error fail-fast**: `load_config` devuelve `Err` con mensaje claro. |
| D3 | Descubrimiento de config | **Cascada con override**: `--config` > `./apohara.toml` > `~/.apohara/config/apohara.toml` > error. Flag global. |
| D4 | Alcance de R1 | **Config real + `check` + stubs honestos.** No implementar daemon/run/shell/plan reales. |
| D5 | Scope de expansión env | **Solo MCPs habilitados.** Un MCP `enabled=false` con `${VAR}` faltante se ignora (no bloquea). Un MCP habilitado con `${VAR}` faltante → error. |

## 4. Arquitectura y flujo de datos

```
CLI args (--config global)
  → resolve_config_path(explicit)   # cascada D3 → PathBuf | ConfigError::NotFound
  → fs::read_to_string              # → ConfigError::Io
  → toml::from_str::<Config>()      # validación tipada D1 → ConfigError::Parse
  → expand_env(&mut Config)         # D2 + D5 → ConfigError::MissingEnvVar
  → Config                          # entregado al handler del subcomando
```

Dos unidades con responsabilidad única:

- **`config` (lib):** resolver ruta, leer, parsear, validar y expandir. No conoce la CLI.
- **`main` (bin):** parsear args, invocar `config`, formatear salida y mapear a `ExitCode`.

## 5. Diseño de componentes

### 5.1 `src/config.rs` (reescrito, serde-nativo)

**Structs** — se conserva la forma actual; cambia el mecanismo de parseo:

```rust
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    #[serde(default)]
    pub framework: FrameworkConfig,
    #[serde(default)]
    pub mcp: Vec<McpServer>,
    #[serde(default)]
    pub skills: SkillsConfig,
    #[serde(default)]
    pub agents: AgentsConfig,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct FrameworkConfig {
    #[serde(default = "default_name")]    pub name: String,      // "apohara"
    #[serde(default = "default_version")] pub version: String,   // "1.0.0"
    pub log_level: Option<String>,
}
impl Default for FrameworkConfig { /* name="apohara", version="1.0.0", log_level=None */ }

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct McpServer {
    pub name: String,              // requerido — serde falla si falta
    pub command: String,           // requerido — corrige el bug del "" silencioso
    #[serde(default)] pub args: Option<Vec<String>>,
    #[serde(default)] pub env: Option<std::collections::HashMap<String, String>>,
    pub enabled: Option<bool>,
}
impl McpServer { pub fn is_enabled(&self) -> bool { self.enabled.unwrap_or(true) } }

// SkillsConfig y AgentsConfig: campos ya Option → #[derive(Default, Deserialize, Serialize)]
```

> **Nota de migración (D1):** los cuatro campos top-level y `framework.name/version` usan
> `#[serde(default)]` para preservar exactamente el comportamiento lenient anterior en esos
> campos, mientras que `mcp[].name` y `mcp[].command` pasan a ser **requeridos** (mejora: ya no
> se aceptan MCPs incompletos en silencio). Un tipo equivocado en cualquier campo ahora falla.

**Error model:**

```rust
#[derive(Debug)]
pub enum ConfigError {
    NotFound { searched: Vec<PathBuf> },
    Io(std::io::Error),
    Parse(toml::de::Error),
    MissingEnvVar { var: String, context: String },
}
// impl Display (mensajes claros en español/inglés), impl std::error::Error,
// impl From<std::io::Error>, impl From<toml::de::Error>. Sin thiserror (manual, dep-free).
```

Mensajes Display esperados (ejemplos):

- `NotFound` → `no se encontró apohara.toml (busqué en: ./apohara.toml, ~/.apohara/config/apohara.toml)`
- `MissingEnvVar` → `variable de entorno ${BRAVE_API_KEY} no definida (requerida por mcp.brave-search)`

**Funciones públicas:**

```rust
pub fn resolve_config_path(explicit: Option<&str>) -> Result<PathBuf, ConfigError>;
pub fn load_config(path: &Path)               -> Result<Config, ConfigError>;
```

- `resolve_config_path`:
  - `Some(p)` → si existe `Ok(p)`, si no `NotFound{searched:[p]}`.
  - `None` → probar `./apohara.toml`, luego `$HOME/.apohara/config/apohara.toml`
    (`HOME` vía `std::env::var`); el primero que exista gana; si ninguno, `NotFound{searched}`.
    Si `HOME` no está definida, el candidato de home se omite (queda solo `./apohara.toml`).
- `load_config`: `read_to_string` → `toml::from_str::<Config>()` → `expand_env(&mut cfg)` → `Ok(cfg)`.

**Expansión de entorno** (privada, sin regex):

```rust
fn expand_env(cfg: &mut Config) -> Result<(), ConfigError>;   // recorre solo MCPs is_enabled()
fn expand_str(s: &str, context: &str) -> Result<String, ConfigError>;  // reemplaza ${VAR}
```

- `expand_str` escanea `${`, busca `}`, extrae el nombre (`[A-Za-z_][A-Za-z0-9_]*`), hace
  `std::env::var(name)`; si falta → `MissingEnvVar{var, context}`. Soporta múltiples `${...}` por string.
  Solo se reconoce la sintaxis `${VAR}`: un `$VAR` sin llaves se deja literal, y un `${` sin `}`
  de cierre se deja literal (no es error de parseo).
- Se aplica a `command`, cada elemento de `args` y cada **valor** de `env` (las claves no se expanden),
  **solo** en servidores con `is_enabled() == true`.

### 5.2 `src/main.rs` (reescrito)

```rust
use apohara_lib::config::{load_config, resolve_config_path, Config, ConfigError};
```

- `--config <PATH>` como arg **global** (`#[arg(long, global = true)]`), heredado por todos los subcomandos.
- Nuevo `Commands::Check`.
- Helper compartido: `fn resolve_and_load(config: Option<String>) -> Result<Config, ConfigError>`
  (= `resolve_config_path` + `load_config`).
- Handlers:
  - `Check` → `resolve_and_load` → imprime resumen (ver 5.3) → `ExitCode::SUCCESS`.
  - `daemon|run|shell|plan` → `resolve_and_load` (fail-fast) → `"[APOHARA] config OK. <cmd>: no implementado aún (R2+)"` → `ExitCode::SUCCESS`.
  - `version` → intacto.
- Cualquier `ConfigError` → `eprintln!("[APOHARA] error: {err}")` + `ExitCode::FAILURE`.

### 5.3 Formato de salida de `check`

```
[APOHARA] config OK (<ruta resuelta>)
 framework: <name> v<version>  log_level=<log_level|none>
 mcp: <N> habilitados, <M> deshabilitados
 skills dirs: [<dir1>, <dir2>, ...]
 agent default: <default|none> (<type|none>)
```

Los conteos y listas salen de los datos reales (no hardcodeados).

## 6. Fuera de alcance (YAGNI)

- ❌ Wirear `log_level → tracing` (fase posterior).
- ❌ Validar contra `apohara.schema.json` en runtime (decidido D1: serde).
- ❌ Reconciliar `apohara.toml` vs `.mcp.json` ni borrar `custom1/custom2` (limpieza aparte).
- ❌ Implementar daemon/run/shell/plan reales (R2+).
- ❌ Tocar las deps de `Cargo.toml` (se necesitan en R2+).

## 7. Estrategia de testing (TDD)

Tests unitarios en `src/config.rs` (`#[cfg(test)]`), con archivos temporales y manipulación de env.
Para evitar carreras por el entorno global del proceso, los tests que muten `std::env` usan nombres
de variable únicos por test (no comparten `BRAVE_API_KEY`, etc.).

| Caso | Esperado |
|------|----------|
| TOML válido completo | `Ok(Config)` con valores correctos |
| `[framework]` ausente | `Ok` con defaults (name="apohara", version="1.0.0") |
| MCP sin `command` | `Err(Parse)` |
| Tipo equivocado (p.ej. `enabled = "yes"`) | `Err(Parse)` |
| `${VAR}` con var definida (MCP habilitado) | expandida al valor real |
| `${VAR}` faltante en MCP habilitado | `Err(MissingEnvVar{var, context="mcp.<name>"})` |
| `${VAR}` faltante en MCP deshabilitado | `Ok` (sin expandir, sin error) |
| Múltiples `${A}${B}` en un string | ambos expandidos |
| `resolve_config_path(Some(existente))` | `Ok(ruta)` |
| `resolve_config_path(Some(inexistente))` | `Err(NotFound)` |
| `resolve_config_path(None)` sin candidatos | `Err(NotFound{searched:[2]})` |

## 8. Criterios de aceptación

Los 7 criterios de §2, más: la suite de tests de §7 pasa, y `cargo clippy` queda sin el warning
de `manual_flatten` afectando a `config.rs` (no se introduce código que lo dispare).
