use std::collections::HashMap;

pub struct JiraMcp;

#[derive(Debug, Clone)]
pub struct JiraIssue {
    pub key: String,
    pub summary: String,
    pub status: String,
}

impl JiraMcp {
    pub fn new() -> Self {
        JiraMcp
    }

    pub fn get_issue(&self, key: &str) -> Result<JiraIssue, String> {
        Ok(JiraIssue {
            key: key.to_string(),
            summary: format!("Issue {}", key),
            status: "Open".to_string(),
        })
    }

    pub fn create_issue(&self, summary: &str, _description: &str) -> Result<String, String> {
        Ok(format!("JIRA-123 created: {}", summary))
    }

    pub fn update_issue(&self, key: &str, _fields: HashMap<String, String>) -> Result<(), String> {
        Ok(())
    }

    pub fn list_issues(&self, _query: &str) -> Result<Vec<JiraIssue>, String> {
        Ok(Vec::new())
    }
}

impl Default for JiraMcp {
    fn default() -> Self {
        Self::new()
    }
}

pub fn jira() -> JiraMcp {
    JiraMcp::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_issue() {
        let jira = JiraMcp::new();
        let result = jira.get_issue("TEST-123");
        assert!(result.is_ok());
        assert_eq!(result.unwrap().key, "TEST-123");
    }
}