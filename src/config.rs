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
