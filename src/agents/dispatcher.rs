use std::collections::HashMap;

pub struct AgentDispatcher;

#[derive(Debug, Clone)]
pub struct AgentMessage {
    pub agent_id: String,
    pub message: String,
    pub context: HashMap<String, String>,
}

impl AgentDispatcher {
    pub fn dispatch(&self, msg: AgentMessage) -> Result<String, String> {
        // Route message to appropriate agent
        let agent_id = &msg.agent_id;
        match agent_id.as_str() {
            "ralph" => Ok("Ralph: Message processed".to_string()),
            "planner" => Ok("Planner: Message processed".to_string()),
            _ => Err(format!("Unknown agent: {}", agent_id)),
        }
    }

    pub fn list_agents(&self) -> Vec<String> {
        vec!["ralph".to_string(), "planner".to_string()]
    }
}

pub fn dispatcher() -> AgentDispatcher {
    AgentDispatcher
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dispatch() {
        let dispatcher = AgentDispatcher;
        let msg = AgentMessage {
            agent_id: "ralph".to_string(),
            message: "test".to_string(),
            context: HashMap::new(),
        };
        assert!(dispatcher.dispatch(msg).is_ok());
    }

    #[test]
    fn test_unknown_agent() {
        let dispatcher = AgentDispatcher;
        let msg = AgentMessage {
            agent_id: "unknown".to_string(),
            message: "test".to_string(),
            context: HashMap::new(),
        };
        assert!(dispatcher.dispatch(msg).is_err());
    }
}