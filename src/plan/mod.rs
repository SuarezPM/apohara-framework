pub mod parser;
pub mod executor;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanModule;

impl PlanModule {
    pub fn new() -> Self {
        PlanModule
    }

    pub fn execute(&self, plan: &Plan) -> Result<String, String> {
        Ok(format!("Executed {} steps", plan.steps.len()))
    }
}

impl Default for PlanModule {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub name: String,
    pub description: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Step {
    pub id: String,
    pub action: String,
    pub target: Option<String>,
    pub conditions: Option<Vec<String>>,
}