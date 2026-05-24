use std::collections::HashMap;

pub struct PreToolHook;

#[derive(Debug, Clone)]
pub struct ToolCall {
    pub name: String,
    pub arguments: HashMap<String, String>,
}

impl PreToolHook {
    pub fn enforce_policy(tool_call: &ToolCall) -> Result<(), String> {
        // Basic policy enforcement - deny dangerous commands
        let dangerous = ["rm", "del", "format", "drop"];
        if dangerous.iter().any(|d| tool_call.name.contains(d)) {
            return Err(format!("Tool '{}' blocked by policy", tool_call.name));
        }
        Ok(())
    }
}

pub fn pre_tool(tool_call: &ToolCall) -> Result<(), String> {
    PreToolHook::enforce_policy(tool_call)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enforce_policy_allows_safe() {
        let tool = ToolCall {
            name: "read".to_string(),
            arguments: HashMap::new(),
        };
        assert!(PreToolHook::enforce_policy(&tool).is_ok());
    }

    #[test]
    fn test_enforce_policy_blocks_dangerous() {
        let tool = ToolCall {
            name: "rm -rf".to_string(),
            arguments: HashMap::new(),
        };
        assert!(PreToolHook::enforce_policy(&tool).is_err());
    }
}