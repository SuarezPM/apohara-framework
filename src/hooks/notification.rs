use crate::hooks::input::NotificationInput;
use crate::hooks::state;
use std::process::Command;

pub fn handle(input: &NotificationInput) -> Option<String> {
    let sent = Command::new("notify-send")
        .arg("APOHARA")
        .arg(&input.message)
        .status()
        .is_ok();
    if !sent {
        let path = state::state_path().with_file_name("notifications.log");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{}", input.message);
        }
    }
    None
}
