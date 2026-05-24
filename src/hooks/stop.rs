use crate::hooks::input::StopInput;
use crate::hooks::output::StopOutput;
use crate::ralph::{ralph_state_path, RalphState};
use std::path::Path;

pub fn handle(input: &StopInput) -> Option<String> {
    let base = if input.cwd.is_empty() {
        Path::new(".")
    } else {
        Path::new(&input.cwd)
    };
    let path = ralph_state_path(base);
    let mut state = RalphState::load_at(&path)?; // sin run RALPH → None (permite parar)
    if state.pending_count() == 0 {
        return None; // completo → permite parar
    }
    if state.block_count >= state.max_iterations {
        return None; // tope alcanzado → permite parar
    }
    let next_text = state.next_pending()?.1.text.clone();
    state.block_count += 1;
    let _ = state.save_at(&path);
    serde_json::to_string(&StopOutput::block(format!("RALPH: continuá con: {next_text}"))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ralph::{RalphTask, TaskStatus};

    fn input_for(dir: &Path) -> StopInput {
        StopInput { cwd: dir.to_string_lossy().to_string() }
    }

    #[test]
    fn test_no_state_allows_stop() {
        let dir = std::env::temp_dir().join("apohara_stop_nostate");
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!(handle(&input_for(&dir)), None);
    }

    #[test]
    fn test_pending_blocks_and_increments() {
        let dir = std::env::temp_dir().join("apohara_stop_pending");
        std::fs::create_dir_all(&dir).unwrap();
        let s = RalphState {
            max_iterations: 50,
            tasks: vec![RalphTask { text: "hacer X".into(), status: TaskStatus::Pending }],
            ..Default::default()
        };
        s.save_at(&ralph_state_path(&dir)).unwrap();
        let out = handle(&input_for(&dir)).unwrap();
        assert!(out.contains("\"decision\":\"block\""), "got: {out}");
        assert!(out.contains("hacer X"));
        let reloaded = RalphState::load_at(&ralph_state_path(&dir)).unwrap();
        assert_eq!(reloaded.block_count, 1);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_complete_allows_stop() {
        let dir = std::env::temp_dir().join("apohara_stop_complete");
        std::fs::create_dir_all(&dir).unwrap();
        let s = RalphState {
            max_iterations: 50,
            tasks: vec![RalphTask { text: "x".into(), status: TaskStatus::Done }],
            ..Default::default()
        };
        s.save_at(&ralph_state_path(&dir)).unwrap();
        assert_eq!(handle(&input_for(&dir)), None);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn test_max_iterations_allows_stop() {
        let dir = std::env::temp_dir().join("apohara_stop_max");
        std::fs::create_dir_all(&dir).unwrap();
        let s = RalphState {
            max_iterations: 3,
            block_count: 3,
            tasks: vec![RalphTask { text: "x".into(), status: TaskStatus::Pending }],
            ..Default::default()
        };
        s.save_at(&ralph_state_path(&dir)).unwrap();
        assert_eq!(handle(&input_for(&dir)), None);
        std::fs::remove_dir_all(&dir).ok();
    }
}
