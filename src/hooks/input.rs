use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct SessionStartInput {
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub cwd: String,
}

#[derive(Debug, Deserialize)]
pub struct PreToolInput {
    pub tool_name: String,
    #[serde(default)]
    pub tool_input: serde_json::Value,
}

#[derive(Debug, Deserialize)]
pub struct PostToolInput {
    #[serde(default)]
    pub tool_name: String,
}

#[derive(Debug, Deserialize)]
pub struct NotificationInput {
    #[serde(default)]
    pub message: String,
}

#[derive(Debug, Deserialize)]
pub struct StopInput {
    #[serde(default)]
    pub cwd: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pre_tool_input() {
        let json = r#"{"tool_name":"Bash","tool_input":{"command":"ls"},"session_id":"x"}"#;
        let i: PreToolInput = serde_json::from_str(json).unwrap();
        assert_eq!(i.tool_name, "Bash");
        assert_eq!(i.tool_input["command"], "ls");
    }

    #[test]
    fn test_parse_session_start_input() {
        let json = r#"{"source":"startup","cwd":"/tmp","hook_event_name":"SessionStart"}"#;
        let i: SessionStartInput = serde_json::from_str(json).unwrap();
        assert_eq!(i.source, "startup");
        assert_eq!(i.cwd, "/tmp");
    }

    #[test]
    fn test_parse_notification_input() {
        let json = r#"{"message":"needs attention"}"#;
        let i: NotificationInput = serde_json::from_str(json).unwrap();
        assert_eq!(i.message, "needs attention");
    }
}
