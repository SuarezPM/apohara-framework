use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase", tag = "status", content = "reason")]
pub enum TaskStatus {
    Pending,
    Done,
    Blocked(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RalphTask {
    pub text: String,
    pub status: TaskStatus,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RalphState {
    pub plan_path: String,
    pub tasks: Vec<RalphTask>,
    pub block_count: u32,
    pub max_iterations: u32,
}

pub fn ralph_state_path(base: &Path) -> PathBuf {
    base.join(".apohara").join("ralph-state.json")
}

/// Extrae tareas de líneas checkbox: `- [ ]`/`- [x]`/`* [ ]` (case-insensitive en la x).
pub fn extract_checkboxes(md: &str) -> Vec<RalphTask> {
    let mut tasks = Vec::new();
    for line in md.lines() {
        let t = line.trim_start();
        let Some(rest) = t.strip_prefix("- ").or_else(|| t.strip_prefix("* ")) else {
            continue;
        };
        let parsed = if let Some(r) = rest.strip_prefix("[ ] ") {
            Some((TaskStatus::Pending, r))
        } else if let Some(r) = rest.strip_prefix("[x] ").or_else(|| rest.strip_prefix("[X] ")) {
            Some((TaskStatus::Done, r))
        } else {
            None
        };
        if let Some((status, text)) = parsed {
            tasks.push(RalphTask { text: text.trim().to_string(), status });
        }
    }
    tasks
}

impl RalphState {
    pub fn load_at(path: &Path) -> Option<RalphState> {
        std::fs::read_to_string(path).ok().and_then(|s| serde_json::from_str(&s).ok())
    }

    pub fn save_at(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let tmp = path.with_extension("json.tmp");
        std::fs::write(&tmp, serde_json::to_string_pretty(self)?)?;
        std::fs::rename(&tmp, path)
    }

    pub fn next_pending(&self) -> Option<(usize, &RalphTask)> {
        self.tasks.iter().enumerate().find(|(_, t)| t.status == TaskStatus::Pending)
    }

    pub fn mark_done(&mut self, n: Option<usize>) -> Result<usize, String> {
        let idx = match n {
            Some(i) => i,
            None => self
                .next_pending()
                .map(|(i, _)| i)
                .ok_or_else(|| "no hay tareas pendientes".to_string())?,
        };
        let task = self.tasks.get_mut(idx).ok_or_else(|| format!("índice fuera de rango: {idx}"))?;
        task.status = TaskStatus::Done;
        Ok(idx)
    }

    pub fn mark_blocked(&mut self, n: usize, reason: String) -> Result<(), String> {
        let task = self.tasks.get_mut(n).ok_or_else(|| format!("índice fuera de rango: {n}"))?;
        task.status = TaskStatus::Blocked(reason);
        Ok(())
    }

    pub fn progress(&self) -> (usize, usize) {
        let done = self.tasks.iter().filter(|t| t.status == TaskStatus::Done).count();
        (done, self.tasks.len())
    }

    pub fn pending_count(&self) -> usize {
        self.tasks.iter().filter(|t| t.status == TaskStatus::Pending).count()
    }

    pub fn is_complete(&self) -> bool {
        self.pending_count() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extract_checkboxes() {
        let md = "# Plan\n- [ ] tarea uno\nprosa suelta\n- [x] tarea dos\n* [ ] tarea tres\n";
        let tasks = extract_checkboxes(md);
        assert_eq!(tasks.len(), 3);
        assert_eq!(tasks[0].text, "tarea uno");
        assert_eq!(tasks[0].status, TaskStatus::Pending);
        assert_eq!(tasks[1].status, TaskStatus::Done);
        assert_eq!(tasks[2].text, "tarea tres");
    }

    #[test]
    fn test_next_pending_skips_done_blocked() {
        let s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Done },
                RalphTask { text: "b".into(), status: TaskStatus::Blocked("x".into()) },
                RalphTask { text: "c".into(), status: TaskStatus::Pending },
            ],
            ..Default::default()
        };
        assert_eq!(s.next_pending().unwrap().0, 2);
    }

    #[test]
    fn test_mark_done_first_pending() {
        let mut s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Pending },
                RalphTask { text: "b".into(), status: TaskStatus::Pending },
            ],
            ..Default::default()
        };
        assert_eq!(s.mark_done(None).unwrap(), 0);
        assert_eq!(s.tasks[0].status, TaskStatus::Done);
    }

    #[test]
    fn test_mark_done_index_and_blocked() {
        let mut s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Pending },
                RalphTask { text: "b".into(), status: TaskStatus::Pending },
            ],
            ..Default::default()
        };
        s.mark_done(Some(1)).unwrap();
        assert_eq!(s.tasks[1].status, TaskStatus::Done);
        s.mark_blocked(0, "razon".into()).unwrap();
        assert_eq!(s.tasks[0].status, TaskStatus::Blocked("razon".into()));
        assert!(s.mark_done(Some(99)).is_err());
    }

    #[test]
    fn test_progress_complete_pending() {
        let s = RalphState {
            tasks: vec![
                RalphTask { text: "a".into(), status: TaskStatus::Done },
                RalphTask { text: "b".into(), status: TaskStatus::Blocked("x".into()) },
            ],
            ..Default::default()
        };
        assert_eq!(s.progress(), (1, 2));
        assert_eq!(s.pending_count(), 0);
        assert!(s.is_complete());
    }

    #[test]
    fn test_save_load_roundtrip() {
        let p = std::env::temp_dir().join("apohara_ralph_rt.json");
        std::fs::remove_file(&p).ok();
        let s = RalphState {
            plan_path: "x.md".into(),
            tasks: vec![RalphTask { text: "x".into(), status: TaskStatus::Pending }],
            block_count: 0,
            max_iterations: 50,
        };
        s.save_at(&p).unwrap();
        let loaded = RalphState::load_at(&p).unwrap();
        assert_eq!(loaded.tasks.len(), 1);
        assert_eq!(loaded.max_iterations, 50);
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn test_load_corrupt_none() {
        let p = std::env::temp_dir().join("apohara_ralph_corrupt.json");
        std::fs::write(&p, "nope{{").unwrap();
        assert!(RalphState::load_at(&p).is_none());
        std::fs::remove_file(&p).ok();
    }

    #[test]
    fn test_ralph_state_path() {
        let p = ralph_state_path(Path::new("/tmp/proj"));
        assert!(p.ends_with("ralph-state.json"));
        assert!(p.to_string_lossy().contains(".apohara"));
    }
}
