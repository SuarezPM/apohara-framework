use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub framework: FrameworkConfig,
    pub mcp: Vec<McpServer>,
    pub skills: SkillsConfig,
    pub agents: AgentsConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FrameworkConfig {
    pub name: String,
    pub version: String,
    pub log_level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServer {
    pub name: String,
    pub command: String,
    pub args: Option<Vec<String>>,
    pub env: Option<std::collections::HashMap<String, String>>,
    pub enabled: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillsConfig {
    pub directories: Option<Vec<String>>,
    pub enabled: Option<Vec<String>>,
    pub disabled: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentsConfig {
    pub default: Option<String>,
    pub r#type: Option<String>,
}

pub fn load_config(path: &std::path::Path) -> Result<Config, Box<dyn std::error::Error>> {
    let content = std::fs::read_to_string(path)?;
    let value: toml::Value = toml::from_str(&content)?;

    let framework = value.get("framework")
        .and_then(|v| v.as_table())
        .map(|t| FrameworkConfig {
            name: t.get("name").and_then(|v| v.as_str()).unwrap_or("apohara").to_string(),
            version: t.get("version").and_then(|v| v.as_str()).unwrap_or("1.0.0").to_string(),
            log_level: t.get("log_level").and_then(|v| v.as_str()).map(String::from),
        })
        .unwrap_or_else(|| FrameworkConfig {
            name: "apohara".to_string(),
            version: "1.0.0".to_string(),
            log_level: None,
        });

    let mcp = value.get("mcp")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter().filter_map(|v| {
                v.as_table().map(|t| McpServer {
                    name: t.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    command: t.get("command").and_then(|v| v.as_str()).unwrap_or("").to_string(),
                    args: t.get("args").and_then(|v| v.as_array()).map(|a| {
                        a.iter().filter_map(|x| x.as_str().map(String::from)).collect()
                    }),
                    env: t.get("env").and_then(|v| v.as_table()).map(|t| {
                        t.iter().filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string()))).collect()
                    }),
                    enabled: t.get("enabled").and_then(|v| v.as_bool()),
                })
            }).collect()
        })
        .unwrap_or_default();

    let skills = value.get("skills")
        .and_then(|v| v.as_table())
        .map(|t| SkillsConfig {
            directories: t.get("directories").and_then(|v| v.as_array()).map(|a| {
                a.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }),
            enabled: t.get("enabled").and_then(|v| v.as_array()).map(|a| {
                a.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }),
            disabled: t.get("disabled").and_then(|v| v.as_array()).map(|a| {
                a.iter().filter_map(|x| x.as_str().map(String::from)).collect()
            }),
        })
        .unwrap_or_else(|| SkillsConfig {
            directories: None,
            enabled: None,
            disabled: None,
        });

    let agents = value.get("agents")
        .and_then(|v| v.as_table())
        .map(|t| AgentsConfig {
            default: t.get("default").and_then(|v| v.as_str()).map(String::from),
            r#type: t.get("type").and_then(|v| v.as_str()).map(String::from),
        })
        .unwrap_or_else(|| AgentsConfig {
            default: None,
            r#type: None,
        });

    Ok(Config {
        framework,
        mcp,
        skills,
        agents,
    })
}