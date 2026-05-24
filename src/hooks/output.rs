use serde::Serialize;

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreToolOutput {
    pub hook_specific_output: PreToolSpecific,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PreToolSpecific {
    pub hook_event_name: String,
    pub permission_decision: String,
    pub permission_decision_reason: String,
}

impl PreToolOutput {
    pub fn deny(reason: String) -> Self {
        PreToolOutput {
            hook_specific_output: PreToolSpecific {
                hook_event_name: "PreToolUse".to_string(),
                permission_decision: "deny".to_string(),
                permission_decision_reason: reason,
            },
        }
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStartOutput {
    pub hook_specific_output: SessionStartSpecific,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionStartSpecific {
    pub hook_event_name: String,
    pub additional_context: String,
}

impl SessionStartOutput {
    pub fn context(ctx: String) -> Self {
        SessionStartOutput {
            hook_specific_output: SessionStartSpecific {
                hook_event_name: "SessionStart".to_string(),
                additional_context: ctx,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pre_tool_output_camelcase() {
        let o = PreToolOutput::deny("peligroso".to_string());
        let s = serde_json::to_string(&o).unwrap();
        assert!(s.contains("\"hookSpecificOutput\""), "got: {s}");
        assert!(s.contains("\"permissionDecision\":\"deny\""));
        assert!(s.contains("\"permissionDecisionReason\":\"peligroso\""));
        assert!(s.contains("\"hookEventName\":\"PreToolUse\""));
    }

    #[test]
    fn test_session_start_output_camelcase() {
        let o = SessionStartOutput::context("APOHARA: repo=x branch=y".to_string());
        let s = serde_json::to_string(&o).unwrap();
        assert!(s.contains("\"additionalContext\":\"APOHARA: repo=x branch=y\""), "got: {s}");
        assert!(s.contains("\"hookEventName\":\"SessionStart\""));
    }
}
