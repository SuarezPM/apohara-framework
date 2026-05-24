use std::process::Command;

pub struct ShellMcp;

impl ShellMcp {
    pub fn new() -> Self {
        ShellMcp
    }

    pub fn execute(&self, cmd: &str) -> Result<String, String> {
        let output = Command::new("sh")
            .arg("-c")
            .arg(cmd)
            .output()
            .map_err(|e| e.to_string())?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Err(String::from_utf8_lossy(&output.stderr).to_string())
        }
    }

    pub fn test_connection(&self) -> Result<bool, String> {
        Ok(true)
    }
}

impl Default for ShellMcp {
    fn default() -> Self {
        Self::new()
    }
}

pub fn shell() -> ShellMcp {
    ShellMcp::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_execute() {
        let shell = ShellMcp::new();
        let result = shell.execute("echo hello");
        assert!(result.is_ok());
        assert!(result.unwrap().contains("hello"));
    }
}