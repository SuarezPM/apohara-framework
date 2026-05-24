use serde_json::{json, Value};
use std::io;
use std::path::{Path, PathBuf};

pub fn state_path() -> PathBuf {
    let base = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join(".apohara").join("state.json")
}

fn default_state() -> Value {
    json!({
        "repo": "unknown",
        "branch": "unknown",
        "contextUsed": 0,
        "contextLimit": 200000,
        "tokensUsed": 0,
        "cost": 0,
        "ralphProgress": "0/10",
        "activeAgents": 0,
        "todosComplete": 0,
        "todosTotal": 0,
        "toolCalls": 0
    })
}

pub fn load_or_default_at(path: &Path) -> Value {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_else(default_state)
}

pub fn write_atomic_at(path: &Path, v: &Value) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(v)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

pub fn update_at<F: FnOnce(&mut Value)>(path: &Path, f: F) -> io::Result<()> {
    let mut v = load_or_default_at(path);
    f(&mut v);
    write_atomic_at(path, &v)
}

pub fn update<F: FnOnce(&mut Value)>(f: F) -> io::Result<()> {
    update_at(&state_path(), f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_default_when_absent() {
        let p = std::env::temp_dir().join("apohara_state_absent_xyz.json");
        std::fs::remove_file(&p).ok();
        let v = load_or_default_at(&p);
        assert_eq!(v["toolCalls"], 0);
        assert_eq!(v["contextLimit"], 200000);
    }

    #[test]
    fn test_load_default_when_corrupt() {
        let p = std::env::temp_dir().join("apohara_state_corrupt.json");
        std::fs::write(&p, "not json{{").unwrap();
        let v = load_or_default_at(&p);
        assert_eq!(v["toolCalls"], 0);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn test_update_increments_and_persists() {
        let p = std::env::temp_dir().join("apohara_state_inc.json");
        std::fs::remove_file(&p).ok();
        let inc = |v: &mut Value| {
            let n = v["toolCalls"].as_i64().unwrap_or(0);
            v["toolCalls"] = json!(n + 1);
        };
        update_at(&p, inc).unwrap();
        update_at(&p, inc).unwrap();
        let v = load_or_default_at(&p);
        assert_eq!(v["toolCalls"], 2);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn test_update_preserves_other_fields() {
        let p = std::env::temp_dir().join("apohara_state_preserve.json");
        std::fs::remove_file(&p).ok();
        update_at(&p, |v| v["repo"] = json!("myrepo")).unwrap();
        update_at(&p, |v| v["branch"] = json!("main")).unwrap();
        let v = load_or_default_at(&p);
        assert_eq!(v["repo"], "myrepo");
        assert_eq!(v["branch"], "main");
        assert_eq!(v["contextLimit"], 200000);
        std::fs::remove_file(&p).ok();
    }
}
