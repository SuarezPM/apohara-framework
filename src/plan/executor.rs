use crate::plan::{Plan, Step};

pub struct PlanExecutor;

impl PlanExecutor {
    pub fn new() -> Self {
        PlanExecutor
    }

    pub fn execute(&self, plan: &Plan) -> Result<Vec<String>, String> {
        let mut results = Vec::new();

        for step in &plan.steps {
            results.push(format!("Executed: {}", step.action));
        }

        Ok(results)
    }

    pub fn execute_step(&self, step: &Step) -> Result<String, String> {
        Ok(format!("Executed: {}", step.action))
    }
}

impl Default for PlanExecutor {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plan::Step;

    #[test]
    fn test_execute_step() {
        let executor = PlanExecutor::new();
        let step = Step {
            id: "1".to_string(),
            action: "test action".to_string(),
            target: None,
            conditions: None,
        };
        assert!(executor.execute_step(&step).is_ok());
    }
}