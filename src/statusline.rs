use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
pub struct StatusInput {
    #[serde(default)]
    pub cwd: String,
    #[serde(default)]
    pub model: ModelInfo,
    #[serde(default)]
    pub workspace: Workspace,
    #[serde(default)]
    pub cost: Cost,
    #[serde(default)]
    pub context_window: ContextWindow,
}

#[derive(Debug, Default, Deserialize)]
pub struct ModelInfo {
    #[serde(default)]
    pub display_name: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct Workspace {
    #[serde(default)]
    pub current_dir: String,
    #[serde(default)]
    pub repo: Option<Repo>,
}

#[derive(Debug, Default, Deserialize)]
pub struct Repo {
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct Cost {
    #[serde(default)]
    pub total_cost_usd: f64,
}

#[derive(Debug, Default, Deserialize)]
pub struct ContextWindow {
    #[serde(default)]
    pub used_percentage: Option<f64>,
}

const BAR_WIDTH: usize = 6;

fn context_bar(pct: f64) -> String {
    let pct = pct.clamp(0.0, 100.0);
    let filled = (((pct / 100.0) * BAR_WIDTH as f64).round() as usize).min(BAR_WIDTH);
    let color = if pct < 60.0 {
        "\x1b[32m"
    } else if pct < 85.0 {
        "\x1b[33m"
    } else {
        "\x1b[31m"
    };
    format!(
        "{color}\u{2595}{}{}\u{258f}\x1b[0m",
        "\u{2588}".repeat(filled),
        "\u{2591}".repeat(BAR_WIDTH - filled)
    )
}

fn repo_name(input: &StatusInput) -> String {
    if let Some(repo) = &input.workspace.repo {
        if !repo.name.is_empty() {
            return repo.name.clone();
        }
    }
    let dir = if !input.workspace.current_dir.is_empty() {
        &input.workspace.current_dir
    } else {
        &input.cwd
    };
    dir.rsplit('/').find(|s| !s.is_empty()).unwrap_or("?").to_string()
}

pub fn render(input: &StatusInput, ralph: Option<(usize, usize)>) -> String {
    let mut parts = vec![format!("[APOHARA] {}", repo_name(input))];
    if let Some((done, total)) = ralph {
        if total > 0 {
            parts.push(format!("ralph {done}/{total}"));
        }
    }
    let pct = input.context_window.used_percentage.unwrap_or(0.0);
    parts.push(format!("ctx {}{}%", context_bar(pct), pct.round() as i64));
    parts.push(format!("${:.2}", input.cost.total_cost_usd));
    if !input.model.display_name.is_empty() {
        parts.push(input.model.display_name.clone());
    }
    parts.join(" | ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> StatusInput {
        serde_json::from_str(
            r#"{
                "model":{"display_name":"Opus"},
                "workspace":{"repo":{"name":"claude-code"},"current_dir":"/x/claude-code"},
                "cost":{"total_cost_usd":0.12},
                "context_window":{"used_percentage":42}
            }"#,
        )
        .unwrap()
    }

    #[test]
    fn test_render_full() {
        let s = render(&sample(), Some((3, 8)));
        assert!(s.contains("[APOHARA] claude-code"), "got: {s}");
        assert!(s.contains("ralph 3/8"));
        assert!(s.contains("42%"));
        assert!(s.contains("$0.12"));
        assert!(s.contains("Opus"));
    }

    #[test]
    fn test_render_no_ralph() {
        let s = render(&sample(), None);
        assert!(!s.contains("ralph"), "got: {s}");
    }

    #[test]
    fn test_render_null_pct() {
        let mut i = sample();
        i.context_window.used_percentage = None;
        assert!(render(&i, None).contains("0%"));
    }

    #[test]
    fn test_repo_name_fallback() {
        let i: StatusInput =
            serde_json::from_str(r#"{"workspace":{"current_dir":"/home/p/myproj"}}"#).unwrap();
        assert_eq!(repo_name(&i), "myproj");
    }

    #[test]
    fn test_context_bar_colors() {
        assert!(context_bar(10.0).contains("\x1b[32m"));
        assert!(context_bar(70.0).contains("\x1b[33m"));
        assert!(context_bar(90.0).contains("\x1b[31m"));
    }

    #[test]
    fn test_context_bar_fill() {
        assert_eq!(context_bar(50.0).matches('\u{2588}').count(), 3);
    }

    #[test]
    fn test_parse_with_unknown_fields() {
        let i: StatusInput =
            serde_json::from_str(r#"{"version":"2.1","unknown_field":123,"model":{"display_name":"Haiku"}}"#)
                .unwrap();
        assert_eq!(i.model.display_name, "Haiku");
    }

    #[test]
    fn test_parse_empty_object() {
        let i: StatusInput = serde_json::from_str("{}").unwrap();
        assert_eq!(i.model.display_name, "");
    }
}
