use std::collections::HashMap;

pub struct PostToolHook;

#[derive(Debug, Clone)]
pub struct ToolResult {
    pub success: bool,
    pub output: String,
    pub error: Option<String>,
}

impl PostToolHook {
    pub fn verify_and_update_state(
        result: &ToolResult,
        _state: &mut HashMap<String, String>,
    ) -> Result<(), String> {
        if !result.success {
            return Err(result.error.clone().unwrap_or_else(|| "Unknown error".to_string()));
        }
        // Update HUD state would go here
        Ok(())
    }
}

pub fn post_tool(result: &ToolResult, state: &mut HashMap<String, String>) -> Result<(), String> {
    PostToolHook::verify_and_update_state(result, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verify_success() {
        let result = ToolResult {
            success: true,
            output: "done".to_string(),
            error: None,
        };
        let mut state = HashMap::new();
        assert!(PostToolHook::verify_and_update_state(&result, &mut state).is_ok());
    }

    #[test]
    fn test_verify_failure() {
        let result = ToolResult {
            success: false,
            output: "".to_string(),
            error: Some("failed".to_string()),
        };
        let mut state = HashMap::new();
        assert!(PostToolHook::verify_and_update_state(&result, &mut state).is_err());
    }
}