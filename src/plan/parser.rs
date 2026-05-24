use crate::plan::Step;

pub struct PlanParser;

impl PlanParser {
    pub fn new() -> Self {
        PlanParser
    }

    pub fn parse(&self, content: &str) -> Result<Vec<Step>, String> {
        let mut steps = Vec::new();
        let mut step_id = 0;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }

            step_id += 1;
            steps.push(Step {
                id: format!("step_{}", step_id),
                action: trimmed.to_string(),
                target: None,
                conditions: None,
            });
        }

        Ok(steps)
    }

    pub fn parse_yaml(&self, content: &str) -> Result<crate::plan::Plan, String> {
        // Simple YAML parser for plans
        let steps = self.parse(content)?;
        Ok(crate::plan::Plan {
            name: "Parsed Plan".to_string(),
            description: String::new(),
            steps,
        })
    }
}

impl Default for PlanParser {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() {
        let parser = PlanParser::new();
        let content = "step 1\nstep 2\n# comment\nstep 3";
        let steps = parser.parse(content).unwrap();
        assert_eq!(steps.len(), 3);
    }
}