# R1 — Carga, validación y expansión de config · Plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Hacer que el binario `apohara` cargue, valide y expanda `apohara.toml`, cablear `main.rs` a `apohara_lib`, añadir `apohara check` y reemplazar los stubs engañosos por mensajes honestos.

**Architecture:** La lib (`config.rs`) resuelve ruta → lee → parsea con serde (validación tipada) → expande `${VAR}` solo en MCPs habilitados, devolviendo `ConfigError`. El binario (`main.rs`) parsea args, invoca la lib y mapea resultados a `ExitCode`. Spec fuente: `docs/superpowers/specs/2026-05-24-r1-config-loading-design.md`.

**Tech Stack:** Rust 2021, `serde`/`toml` (ya en `Cargo.toml`), `clap` (derive). Sin deps nuevas.

---

## Estructura de archivos

| Archivo | Responsabilidad | Acción |
|---------|-----------------|--------|
| `src/config.rs` | Tipos de config, `ConfigError`, `load_config`, `resolve_config_path`, expansión env | Reescritura (Tasks 1-3) |
| `src/lib.rs` | Re-exports públicos | Modificar exports (Tasks 1, 3) |
| `src/main.rs` | CLI: args, despacho, salida, exit codes | Reescritura (Task 4) |
| `Cargo.toml` | — | Sin cambios |

Decomposición: Task 1 (parser serde + errores), Task 2 (expansión env), Task 3 (descubrimiento de ruta), Task 4 (CLI). Cada task deja el crate compilando, sin warnings, con tests en verde.

---

## Task 1: Parser serde-nativo + ConfigError

**Files:**
- Modify: `src/config.rs` (reescritura completa del archivo)
- Modify: `src/lib.rs:8`

- [ ] **Step 1: Escribir los tests que fallan**

Reemplazar todo el contenido de `src/config.rs` por structs + `ConfigError` + `load_config` (parse, sin expansión todavía) + tests. Pegar este archivo completo:

```rust
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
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

fn default_name() -> String {
    "apohara".to_string()
}
fn default_version() -> String {
    "1.0.0".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkConfig {
    #[serde(default = "default_name")]
    pub name: String,
    #[serde(default = "default_version")]
    pub version: String,
    pub log_level: Option<String>,
}

impl Default for FrameworkConfig {
    fn default() -> Self {
        FrameworkConfig {
            name: default_name(),
            version: default_version(),
            log_level: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    pub command: String,
    #[serde(default)]
    pub args: Option<Vec<String>>,
    #[serde(default)]
    pub env: Option<std::collections::HashMap<String, String>>,
    pub enabled: Option<bool>,
}

impl McpServer {
    pub fn is_enabled(&self) -> bool {
        self.enabled.unwrap_or(true)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SkillsConfig {
    pub directories: Option<Vec<String>>,
    pub enabled: Option<Vec<String>>,
    pub disabled: Option<Vec<String>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AgentsConfig {
    pub default: Option<String>,
    #[serde(rename = "type")]
    pub r#type: Option<String>,
}

#[derive(Debug)]
pub enum ConfigError {
    NotFound { searched: Vec<PathBuf> },
    Io(std::io::Error),
    Parse(toml::de::Error),
    MissingEnvVar { var: String, context: String },
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::NotFound { searched } => {
                let paths = searched
                    .iter()
                    .map(|p| p.display().to_string())
                    .collect::<Vec<_>>()
                    .join(", ");
                write!(f, "no se encontró apohara.toml (busqué en: {paths})")
            }
            ConfigError::Io(e) => write!(f, "error de E/S leyendo la config: {e}"),
            ConfigError::Parse(e) => write!(f, "config inválida: {e}"),
            ConfigError::MissingEnvVar { var, context } => write!(
                f,
                "variable de entorno ${{{var}}} no definida (requerida por {context})"
            ),
        }
    }
}

impl std::error::Error for ConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ConfigError::Io(e) => Some(e),
            ConfigError::Parse(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for ConfigError {
    fn from(e: std::io::Error) -> Self {
        ConfigError::Io(e)
    }
}

impl From<toml::de::Error> for ConfigError {
    fn from(e: toml::de::Error) -> Self {
        ConfigError::Parse(e)
    }
}

pub fn load_config(path: &Path) -> Result<Config, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    let cfg: Config = toml::from_str(&content)?;
    Ok(cfg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_valid_minimal() {
        let toml = r#"
[framework]
name = "apohara"
version = "1.0.0"

[[mcp]]
name = "shell"
command = "sh"
enabled = true
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        assert_eq!(cfg.framework.name, "apohara");
        assert_eq!(cfg.mcp.len(), 1);
        assert_eq!(cfg.mcp[0].command, "sh");
        assert!(cfg.mcp[0].is_enabled());
    }

    #[test]
    fn test_missing_command_is_error() {
        let toml = r#"
[[mcp]]
name = "broken"
"#;
        let res: Result<Config, _> = toml::from_str(toml);
        assert!(res.is_err(), "un MCP sin command debe fallar la validación");
    }

    #[test]
    fn test_wrong_type_is_error() {
        let toml = r#"
[[mcp]]
name = "x"
command = "y"
enabled = "yes"
"#;
        let res: Result<Config, _> = toml::from_str(toml);
        assert!(res.is_err());
    }

    #[test]
    fn test_framework_defaults_when_absent() {
        let cfg: Config = toml::from_str("").unwrap();
        assert_eq!(cfg.framework.name, "apohara");
        assert_eq!(cfg.framework.version, "1.0.0");
        assert!(cfg.mcp.is_empty());
    }

    #[test]
    fn test_is_enabled_defaults_true() {
        let toml = r#"
[[mcp]]
name = "x"
command = "y"
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        assert!(cfg.mcp[0].is_enabled());
    }

    #[test]
    fn test_config_error_display() {
        let e = ConfigError::MissingEnvVar {
            var: "BRAVE_API_KEY".to_string(),
            context: "mcp.brave-search".to_string(),
        };
        let s = e.to_string();
        assert!(s.contains("${BRAVE_API_KEY}"), "got: {s}");
        assert!(s.contains("mcp.brave-search"));

        let nf = ConfigError::NotFound {
            searched: vec![PathBuf::from("./apohara.toml")],
        };
        assert!(nf.to_string().contains("apohara.toml"));
    }

    #[test]
    fn test_load_config_reads_file() {
        use std::io::Write;
        let path = std::env::temp_dir().join("apohara_t1_load.toml");
        let mut f = std::fs::File::create(&path).unwrap();
        write!(f, "[framework]\nname=\"x\"\nversion=\"9\"\n").unwrap();
        let cfg = load_config(&path).unwrap();
        assert_eq!(cfg.framework.name, "x");
        assert_eq!(cfg.framework.version, "9");
        std::fs::remove_file(&path).ok();
    }
}
```

También actualizar `src/lib.rs:8` para exportar `ConfigError`:

```rust
pub use config::{load_config, Config, ConfigError};
```

- [ ] **Step 2: Correr los tests para verificar que compilan y pasan**

Run: `cargo test --lib config::tests`
Expected: PASS — 7 tests de `config::tests` en verde. (Es un RED→GREEN sobre el parser viejo: `test_missing_command_is_error` y `test_wrong_type_is_error` solo pasan con la validación de serde; con el parser manual anterior no existían.)

- [ ] **Step 3: Verificar build limpio**

Run: `cargo build 2>&1 | grep "warning:"`
Expected: exactamente las 2 líneas preexistentes de `mcp/memory.rs` (`field 'entries' is never read` y `generated 1 warning`). Ninguna warning que mencione `config.rs`.

- [ ] **Step 4: Commit**

```bash
git add src/config.rs src/lib.rs
git commit -m "feat(config): parser serde-nativo + ConfigError" \
  -m "Reemplaza el parser manual con toml::Value por #[derive(Deserialize)] + toml::from_str. mcp.name/command pasan a requeridos (corrige el bug del valor vacio silencioso). Anade enum ConfigError con Display claro." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 2: Expansión de `${VAR}` en MCPs habilitados

**Files:**
- Modify: `src/config.rs` (añadir `expand_str`/`expand_env`; modificar `load_config`; añadir tests)

- [ ] **Step 1: Escribir los tests que fallan**

Añadir estos tests **dentro** del bloque `mod tests` de `src/config.rs` (antes del `}` de cierre del módulo):

```rust
    #[test]
    fn test_expand_str_replaces_var() {
        std::env::set_var("APOHARA_T_EXPAND_OK", "secret123");
        let out = expand_str("key=${APOHARA_T_EXPAND_OK}", "ctx").unwrap();
        assert_eq!(out, "key=secret123");
        std::env::remove_var("APOHARA_T_EXPAND_OK");
    }

    #[test]
    fn test_expand_str_missing_var_errors() {
        std::env::remove_var("APOHARA_T_EXPAND_MISSING");
        let res = expand_str("${APOHARA_T_EXPAND_MISSING}", "mcp.foo");
        match res {
            Err(ConfigError::MissingEnvVar { var, context }) => {
                assert_eq!(var, "APOHARA_T_EXPAND_MISSING");
                assert_eq!(context, "mcp.foo");
            }
            other => panic!("esperaba MissingEnvVar, got {other:?}"),
        }
    }

    #[test]
    fn test_expand_str_multiple_vars() {
        std::env::set_var("APOHARA_T_A", "1");
        std::env::set_var("APOHARA_T_B", "2");
        let out = expand_str("a${APOHARA_T_A}b${APOHARA_T_B}c", "ctx").unwrap();
        assert_eq!(out, "a1b2c");
        std::env::remove_var("APOHARA_T_A");
        std::env::remove_var("APOHARA_T_B");
    }

    #[test]
    fn test_expand_str_no_braces_literal() {
        let out = expand_str("$HOME and ${ unclosed", "ctx").unwrap();
        assert_eq!(out, "$HOME and ${ unclosed");
    }

    #[test]
    fn test_expand_str_invalid_name_literal() {
        let out = expand_str("${FOO-BAR}", "ctx").unwrap();
        assert_eq!(out, "${FOO-BAR}");
    }

    #[test]
    fn test_expand_str_no_vars() {
        assert_eq!(expand_str("plain", "ctx").unwrap(), "plain");
    }

    #[test]
    fn test_expand_env_enabled_expanded() {
        std::env::set_var("APOHARA_T_ENABLED", "tok");
        let toml = r#"
[[mcp]]
name = "gh"
command = "npx"
enabled = true
env = { TOKEN = "${APOHARA_T_ENABLED}" }
"#;
        let mut cfg: Config = toml::from_str(toml).unwrap();
        expand_env(&mut cfg).unwrap();
        assert_eq!(cfg.mcp[0].env.as_ref().unwrap()["TOKEN"], "tok");
        std::env::remove_var("APOHARA_T_ENABLED");
    }

    #[test]
    fn test_expand_env_disabled_skipped() {
        std::env::remove_var("APOHARA_T_DISABLED_MISSING");
        let toml = r#"
[[mcp]]
name = "off"
command = "npx"
enabled = false
env = { KEY = "${APOHARA_T_DISABLED_MISSING}" }
"#;
        let mut cfg: Config = toml::from_str(toml).unwrap();
        assert!(expand_env(&mut cfg).is_ok());
        assert_eq!(
            cfg.mcp[0].env.as_ref().unwrap()["KEY"],
            "${APOHARA_T_DISABLED_MISSING}"
        );
    }

    #[test]
    fn test_expand_env_enabled_missing_errors() {
        std::env::remove_var("APOHARA_T_ENABLED_MISSING");
        let toml = r#"
[[mcp]]
name = "search"
command = "npx"
enabled = true
env = { K = "${APOHARA_T_ENABLED_MISSING}" }
"#;
        let mut cfg: Config = toml::from_str(toml).unwrap();
        match expand_env(&mut cfg) {
            Err(ConfigError::MissingEnvVar { context, .. }) => {
                assert_eq!(context, "mcp.search")
            }
            other => panic!("esperaba MissingEnvVar, got {other:?}"),
        }
    }

    #[test]
    fn test_load_config_expands_env() {
        use std::io::Write;
        std::env::set_var("APOHARA_T_LOADCFG", "xyz");
        let path = std::env::temp_dir().join("apohara_t2_load.toml");
        let mut f = std::fs::File::create(&path).unwrap();
        write!(
            f,
            "[[mcp]]\nname=\"a\"\ncommand=\"${{APOHARA_T_LOADCFG}}\"\nenabled=true\n"
        )
        .unwrap();
        let cfg = load_config(&path).unwrap();
        assert_eq!(cfg.mcp[0].command, "xyz");
        std::env::remove_var("APOHARA_T_LOADCFG");
        std::fs::remove_file(&path).ok();
    }
```

- [ ] **Step 2: Correr los tests para verificar que fallan**

Run: `cargo test --lib config::tests::test_expand 2>&1 | tail -20`
Expected: FAIL al compilar — `cannot find function expand_str` / `expand_env` in this scope.

- [ ] **Step 3: Implementar `expand_str` y `expand_env`, e integrarlas en `load_config`**

Añadir estas dos funciones privadas **antes** del `#[cfg(test)]`:

```rust
fn expand_str(s: &str, context: &str) -> Result<String, ConfigError> {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(start) = rest.find("${") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        if let Some(close) = after.find('}') {
            let name = &after[..close];
            let valid = !name.is_empty()
                && name
                    .bytes()
                    .next()
                    .is_some_and(|b| b.is_ascii_alphabetic() || b == b'_')
                && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
            if valid {
                match std::env::var(name) {
                    Ok(val) => out.push_str(&val),
                    Err(_) => {
                        return Err(ConfigError::MissingEnvVar {
                            var: name.to_string(),
                            context: context.to_string(),
                        })
                    }
                }
                rest = &after[close + 1..];
                continue;
            }
        }
        // `${` malformado o nombre inválido → emitir literal y seguir escaneando
        out.push_str("${");
        rest = after;
    }
    out.push_str(rest);
    Ok(out)
}

fn expand_env(cfg: &mut Config) -> Result<(), ConfigError> {
    for server in cfg.mcp.iter_mut() {
        if !server.is_enabled() {
            continue;
        }
        let ctx = format!("mcp.{}", server.name);
        server.command = expand_str(&server.command, &ctx)?;
        if let Some(args) = server.args.as_mut() {
            for a in args.iter_mut() {
                *a = expand_str(a, &ctx)?;
            }
        }
        if let Some(env) = server.env.as_mut() {
            for v in env.values_mut() {
                *v = expand_str(v, &ctx)?;
            }
        }
    }
    Ok(())
}
```

Modificar `load_config` para llamar a `expand_env` (reemplazar la función entera):

```rust
pub fn load_config(path: &Path) -> Result<Config, ConfigError> {
    let content = std::fs::read_to_string(path)?;
    let mut cfg: Config = toml::from_str(&content)?;
    expand_env(&mut cfg)?;
    Ok(cfg)
}
```

- [ ] **Step 4: Correr los tests para verificar que pasan**

Run: `cargo test --lib config::tests`
Expected: PASS — todos los tests de config (los 7 de Task 1 + los 10 nuevos) en verde.

- [ ] **Step 5: Commit**

```bash
git add src/config.rs
git commit -m "feat(config): expansion de variables de entorno en MCPs habilitados" \
  -m "expand_str reemplaza \${VAR} via std::env::var (solo sintaxis con llaves; literal si falta cierre o el nombre es invalido). expand_env recorre command/args/env de MCPs habilitados; var faltante en MCP habilitado es error fail-fast, en deshabilitado se omite." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 3: Descubrimiento de config por cascada

**Files:**
- Modify: `src/config.rs` (añadir `first_existing` + `resolve_config_path` + tests)
- Modify: `src/lib.rs:8`

- [ ] **Step 1: Escribir los tests que fallan**

Añadir dentro de `mod tests` (antes del `}` de cierre del módulo):

```rust
    #[test]
    fn test_first_existing_finds_file() {
        use std::io::Write;
        let path = std::env::temp_dir().join("apohara_t3_fe.toml");
        std::fs::File::create(&path).unwrap().write_all(b"x").unwrap();
        let got = first_existing(vec![PathBuf::from("/nope/x.toml"), path.clone()]).unwrap();
        assert_eq!(got, path);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn test_first_existing_none() {
        let res = first_existing(vec![
            PathBuf::from("/definitely/missing/a.toml"),
            PathBuf::from("/definitely/missing/b.toml"),
        ]);
        match res {
            Err(ConfigError::NotFound { searched }) => assert_eq!(searched.len(), 2),
            other => panic!("esperaba NotFound, got {other:?}"),
        }
    }

    #[test]
    fn test_resolve_explicit_existing() {
        use std::io::Write;
        let path = std::env::temp_dir().join("apohara_t3_explicit.toml");
        std::fs::File::create(&path).unwrap().write_all(b"x").unwrap();
        let got = resolve_config_path(Some(path.to_str().unwrap())).unwrap();
        assert_eq!(got, path);
        std::fs::remove_file(&path).ok();
    }

    #[test]
    fn test_resolve_explicit_missing() {
        let res = resolve_config_path(Some("/definitely/missing/apohara.toml"));
        assert!(matches!(res, Err(ConfigError::NotFound { .. })));
    }
```

- [ ] **Step 2: Correr los tests para verificar que fallan**

Run: `cargo test --lib config::tests::test_resolve 2>&1 | tail -20`
Expected: FAIL al compilar — `cannot find function resolve_config_path` / `first_existing`.

- [ ] **Step 3: Implementar `first_existing` y `resolve_config_path`**

Añadir antes del `#[cfg(test)]`:

```rust
fn first_existing(candidates: Vec<PathBuf>) -> Result<PathBuf, ConfigError> {
    match candidates.iter().find(|c| c.is_file()) {
        Some(found) => Ok(found.clone()),
        None => Err(ConfigError::NotFound {
            searched: candidates,
        }),
    }
}

pub fn resolve_config_path(explicit: Option<&str>) -> Result<PathBuf, ConfigError> {
    if let Some(p) = explicit {
        return first_existing(vec![PathBuf::from(p)]);
    }
    let mut candidates = vec![PathBuf::from("apohara.toml")];
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(PathBuf::from(home).join(".apohara/config/apohara.toml"));
    }
    first_existing(candidates)
}
```

Actualizar `src/lib.rs:8`:

```rust
pub use config::{load_config, resolve_config_path, Config, ConfigError};
```

- [ ] **Step 4: Correr los tests para verificar que pasan**

Run: `cargo test --lib config::tests`
Expected: PASS — todos los tests de config en verde (21 en total).

- [ ] **Step 5: Commit**

```bash
git add src/config.rs src/lib.rs
git commit -m "feat(config): descubrimiento de config por cascada" \
  -m "resolve_config_path: --config explicito > ./apohara.toml > ~/.apohara/config/apohara.toml > NotFound. Helper first_existing testeable por inyeccion de candidatos. HOME sin definir omite ese candidato." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Task 4: Cablear `main.rs` a `apohara_lib` + comando `check`

**Files:**
- Modify: `src/main.rs` (reescritura completa)

- [ ] **Step 1: Reescribir `src/main.rs`**

Reemplazar todo el contenido de `src/main.rs` por:

```rust
use apohara_lib::config::{load_config, resolve_config_path, Config, ConfigError};
use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(name = "apohara")]
#[command(about = "APOHARA Framework - Agentic Pipeline Orchestration", long_about = None)]
struct Cli {
    /// Ruta explícita a apohara.toml (override del descubrimiento por cascada)
    #[arg(long, global = true)]
    config: Option<String>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Carga y valida la config, imprime un resumen
    Check,
    Daemon,
    Run {
        #[arg(short, long)]
        plan: Option<String>,
        #[arg(short, long)]
        skill: Option<String>,
    },
    Shell {
        #[arg(short, long)]
        agent: Option<String>,
    },
    Plan {
        #[arg(short, long)]
        file: Option<String>,
    },
    Version,
}

fn resolve_and_load(config: Option<&str>) -> Result<(PathBuf, Config), ConfigError> {
    let path = resolve_config_path(config)?;
    let cfg = load_config(&path)?;
    Ok((path, cfg))
}

fn print_summary(path: &Path, cfg: &Config) {
    let enabled = cfg.mcp.iter().filter(|m| m.is_enabled()).count();
    let disabled = cfg.mcp.len() - enabled;
    let log_level = cfg.framework.log_level.as_deref().unwrap_or("none");
    let dirs = cfg.skills.directories.clone().unwrap_or_default();
    let default_agent = cfg.agents.default.as_deref().unwrap_or("none");
    let agent_type = cfg.agents.r#type.as_deref().unwrap_or("none");
    println!("[APOHARA] config OK ({})", path.display());
    println!(
        " framework: {} v{}  log_level={}",
        cfg.framework.name, cfg.framework.version, log_level
    );
    println!(" mcp: {enabled} habilitados, {disabled} deshabilitados");
    println!(" skills dirs: {dirs:?}");
    println!(" agent default: {default_agent} ({agent_type})");
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    // `version` no necesita config.
    if let Commands::Version = cli.command {
        println!("apohara {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }

    let (path, cfg) = match resolve_and_load(cli.config.as_deref()) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("[APOHARA] error: {e}");
            return ExitCode::FAILURE;
        }
    };

    match cli.command {
        Commands::Check => print_summary(&path, &cfg),
        Commands::Daemon => println!("[APOHARA] config OK. daemon: no implementado aún (R2+)"),
        Commands::Run { .. } => println!("[APOHARA] config OK. run: no implementado aún (R2+)"),
        Commands::Shell { .. } => println!("[APOHARA] config OK. shell: no implementado aún (R2+)"),
        Commands::Plan { .. } => println!("[APOHARA] config OK. plan: no implementado aún (R2+)"),
        Commands::Version => unreachable!(),
    }
    ExitCode::SUCCESS
}
```

- [ ] **Step 2: Verificar build sin warnings nuevos**

Run: `cargo build 2>&1 | grep "warning:"`
Expected: exactamente las 2 líneas preexistentes de `mcp/memory.rs`. Ninguna warning que mencione `config.rs` ni `main.rs`.

- [ ] **Step 3: Verificación manual — `version` y `check` (camino feliz)**

```bash
cargo run -q -- version
```
Expected: `apohara 1.0.0`

```bash
printf '[framework]\nname="demo"\nversion="0.1"\nlog_level="info"\n\n[[mcp]]\nname="shell"\ncommand="sh"\nenabled=true\n\n[[mcp]]\nname="off"\ncommand="x"\nenabled=false\n\n[skills]\ndirectories=["skills"]\n\n[agents]\ndefault="ralph"\ntype="autonomous"\n' > /tmp/apohara-ok.toml
cargo run -q -- check --config /tmp/apohara-ok.toml; echo "exit=$?"
```
Expected:
```
[APOHARA] config OK (/tmp/apohara-ok.toml)
 framework: demo v0.1  log_level=info
 mcp: 1 habilitados, 1 deshabilitados
 skills dirs: ["skills"]
 agent default: ralph (autonomous)
exit=0
```

- [ ] **Step 4: Verificación manual — caminos de error (exit ≠ 0)**

```bash
# TOML inválido
printf 'not valid toml = = =\n' > /tmp/apohara-bad.toml
cargo run -q -- check --config /tmp/apohara-bad.toml; echo "exit=$?"
```
Expected: `[APOHARA] error: config inválida: ...` y `exit=1`

```bash
# Config inexistente
cargo run -q -- check --config /tmp/no-existe.toml; echo "exit=$?"
```
Expected: `[APOHARA] error: no se encontró apohara.toml (busqué en: /tmp/no-existe.toml)` y `exit=1`

```bash
# Env faltante en MCP habilitado (fail-fast)
printf '[[mcp]]\nname="search"\ncommand="npx"\nenabled=true\nenv={ K = "${APOHARA_NO_EXISTE}" }\n' > /tmp/apohara-env.toml
cargo run -q -- check --config /tmp/apohara-env.toml; echo "exit=$?"
```
Expected: `[APOHARA] error: variable de entorno ${APOHARA_NO_EXISTE} no definida (requerida por mcp.search)` y `exit=1`

- [ ] **Step 5: Verificación manual — stub honesto**

```bash
cargo run -q -- daemon --config /tmp/apohara-ok.toml; echo "exit=$?"
```
Expected: `[APOHARA] config OK. daemon: no implementado aún (R2+)` y `exit=0`

- [ ] **Step 6: Commit**

```bash
rm -f /tmp/apohara-ok.toml /tmp/apohara-bad.toml /tmp/apohara-env.toml
git add src/main.rs
git commit -m "feat(cli): cablear main.rs a apohara_lib + comando check" \
  -m "main.rs usa apohara_lib::config. --config global con cascada. Nuevo 'apohara check' (resumen + exit 0/1). daemon/run/shell/plan cargan config y reportan 'no implementado aun (R2+)' en vez del println enganoso." \
  -m "Co-Authored-By: Claude Opus 4.7 <noreply@anthropic.com>"
```

---

## Verificación final (no requiere commit)

- [ ] **Suite completa de tests**

Run: `cargo test`
Expected: todos en verde (los 18 preexistentes + los nuevos de `config`).

- [ ] **Clippy sin warnings nuevos**

Run: `cargo clippy 2>&1 | grep "warning:"`
Expected: solo las warnings preexistentes (`entries` en `mcp/memory.rs` y `manual_flatten`/`if let` en `mcp/filesystem.rs`). Ninguna nueva de `config.rs` ni `main.rs`. (Ambas preexistentes quedan fuera del alcance de R1; ver spec §6.)

- [ ] **Smoke del binario release**

Run: `cargo build --release && ./target/release/apohara version`
Expected: `apohara 1.0.0`

---

## Cobertura del spec (self-review)

| Requisito spec | Task |
|----------------|------|
| §2.1 build/clippy/test limpios | Verificación final |
| §2.2 `check` válido → resumen, exit 0 | Task 4 Step 3 |
| §2.3 `check` inválido → stderr, exit ≠ 0 | Task 4 Step 4 |
| §2.4 MCP sin `command` → error | Task 1 (`test_missing_command_is_error`) |
| §2.5 `${VAR}` expand / falta enabled→err / disabled→ok | Task 2 |
| §2.6 stubs honestos | Task 4 Step 5 |
| §2.7 `main.rs` usa `apohara_lib` | Task 4 Step 1 |
| §5.1 ConfigError + structs serde + `is_enabled` | Task 1 |
| §5.1 `expand_str`/`expand_env` (solo enabled, sintaxis `${}`) | Task 2 |
| §5.1 `resolve_config_path` + cascada + HOME unset | Task 3 |
| §5.2 `--config` global, Check, stubs, exit codes | Task 4 |
| §5.3 formato de salida de `check` | Task 4 Step 3 |
| §7 casos de test | Tasks 1-3 |
