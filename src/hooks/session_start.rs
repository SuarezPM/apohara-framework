use std::collections::HashMap;

pub struct SessionStartHook;

impl SessionStartHook {
    pub fn inject_context(context: &mut HashMap<String, String>) {
        context.insert("framework".to_string(), "apohara".to_string());
        context.insert("version".to_string(), "1.0.0".to_string());
        context.insert("session_id".to_string(), format!("sess_{}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
    }
}

pub fn session_start(context: &mut HashMap<String, String>) {
    SessionStartHook::inject_context(context);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_inject_context() {
        let mut context = HashMap::new();
        SessionStartHook::inject_context(&mut context);
        assert_eq!(context.get("framework"), Some(&"apohara".to_string()));
    }
}