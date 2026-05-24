pub mod input;
pub mod notification;
pub mod output;
pub mod post_tool;
pub mod pre_tool;
pub mod session_start;
pub mod state;
pub mod stop;

use crate::config::Config;

#[derive(Debug)]
pub enum HookError {
    UnknownEvent(String),
    Parse(serde_json::Error),
}

impl std::fmt::Display for HookError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HookError::UnknownEvent(e) => write!(f, "evento de hook desconocido: {e}"),
            HookError::Parse(e) => write!(f, "stdin de hook inválido: {e}"),
        }
    }
}

impl std::error::Error for HookError {}

impl From<serde_json::Error> for HookError {
    fn from(e: serde_json::Error) -> Self {
        HookError::Parse(e)
    }
}

/// Procesa un evento de hook. Devuelve `Ok(Some(stdout))` para imprimir, `Ok(None)` para no
/// imprimir nada, o `Err` ante evento desconocido / stdin inválido (el binario lo traga: fail-safe).
pub fn run(event: &str, stdin: &str, cfg: &Config) -> Result<Option<String>, HookError> {
    match event {
        "session-start" => {
            let input = serde_json::from_str(stdin)?;
            Ok(session_start::handle(&input))
        }
        "pre-tool" => {
            let input = serde_json::from_str(stdin)?;
            Ok(pre_tool::handle(&input, cfg))
        }
        "post-tool" => {
            let _input: input::PostToolInput = serde_json::from_str(stdin)?;
            Ok(post_tool::handle())
        }
        "notification" => {
            let input = serde_json::from_str(stdin)?;
            Ok(notification::handle(&input))
        }
        "stop" => {
            let input = serde_json::from_str(stdin)?;
            Ok(stop::handle(&input))
        }
        other => Err(HookError::UnknownEvent(other.to_string())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run_unknown_event() {
        let cfg = Config::default();
        assert!(matches!(run("bogus", "{}", &cfg), Err(HookError::UnknownEvent(_))));
    }

    #[test]
    fn test_run_malformed_stdin() {
        let cfg = Config::default();
        assert!(run("pre-tool", "not json", &cfg).is_err());
    }

    #[test]
    fn test_run_pre_tool_safe_returns_none() {
        let cfg = Config::default();
        let stdin = r#"{"tool_name":"Bash","tool_input":{"command":"ls -la"}}"#;
        assert_eq!(run("pre-tool", stdin, &cfg).unwrap(), None);
    }

    #[test]
    fn test_run_pre_tool_dangerous_denies() {
        let cfg = Config::default();
        let stdin = r#"{"tool_name":"Bash","tool_input":{"command":"rm -rf /"}}"#;
        let out = run("pre-tool", stdin, &cfg).unwrap().unwrap();
        assert!(out.contains("\"permissionDecision\":\"deny\""), "got: {out}");
    }
}
