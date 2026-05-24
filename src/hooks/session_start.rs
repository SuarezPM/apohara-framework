use crate::hooks::input::SessionStartInput;
use crate::hooks::output::SessionStartOutput;
use crate::hooks::state;
use serde_json::json;
use std::process::Command;

fn git(cwd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new("git").arg("-C").arg(cwd).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn build_context(repo: &str, branch: &str) -> String {
    format!("APOHARA: repo={repo} branch={branch}")
}

pub fn handle(input: &SessionStartInput) -> Option<String> {
    let cwd = if input.cwd.is_empty() {
        ".".to_string()
    } else {
        input.cwd.clone()
    };
    let repo = git(&cwd, &["rev-parse", "--show-toplevel"])
        .and_then(|p| p.rsplit('/').next().map(String::from))
        .unwrap_or_else(|| "unknown".to_string());
    let branch =
        git(&cwd, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_else(|| "unknown".to_string());

    let _ = state::update(|v| {
        v["repo"] = json!(repo);
        v["branch"] = json!(branch);
    });

    serde_json::to_string(&SessionStartOutput::context(build_context(&repo, &branch))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_context() {
        assert_eq!(build_context("myrepo", "main"), "APOHARA: repo=myrepo branch=main");
    }
}
