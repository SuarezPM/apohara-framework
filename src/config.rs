use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub framework: FrameworkConfig,
    #[serde(default)]
    pub mcp: Vec<McpServer>,
    #[serde(default)]
    pub skills: SkillsConfig,
    #[serde(default)]
    pub agents: AgentsConfig,
    #[serde(default)]
    pub hooks: HooksConfig,
    #[serde(default)]
    pub ralph: RalphConfig,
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

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HooksConfig {
    #[serde(default)]
    pub pre_tool: PreToolConfig,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PreToolConfig {
    #[serde(default)]
    pub deny: Vec<String>,
}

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
    let mut cfg: Config = toml::from_str(&content)?;
    expand_env(&mut cfg)?;
    Ok(cfg)
}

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

    #[test]
    fn test_hooks_config_parses() {
        let toml = r#"
[hooks.pre_tool]
deny = ["foo", "bar"]
"#;
        let cfg: Config = toml::from_str(toml).unwrap();
        assert_eq!(cfg.hooks.pre_tool.deny, vec!["foo".to_string(), "bar".to_string()]);
    }

    #[test]
    fn test_hooks_config_defaults_empty() {
        let cfg: Config = toml::from_str("").unwrap();
        assert!(cfg.hooks.pre_tool.deny.is_empty());
    }

    #[test]
    fn test_config_default_works() {
        let cfg = Config::default();
        assert_eq!(cfg.framework.name, "apohara");
        assert!(cfg.hooks.pre_tool.deny.is_empty());
    }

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
}
