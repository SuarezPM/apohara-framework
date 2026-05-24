use std::path::Path;
use std::fs;

pub struct FilesystemMcp;

impl FilesystemMcp {
    pub fn new() -> Self {
        FilesystemMcp
    }

    pub fn read(&self, path: &Path) -> Result<String, String> {
        fs::read_to_string(path).map_err(|e| e.to_string())
    }

    pub fn write(&self, path: &Path, content: &str) -> Result<(), String> {
        fs::write(path, content).map_err(|e| e.to_string())
    }

    pub fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    pub fn list_dir(&self, path: &Path) -> Result<Vec<String>, String> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(path).map_err(|e| e.to_string())? {
            if let Ok(entry) = entry {
                if let Some(name) = entry.file_name().to_str() {
                    entries.push(name.to_string());
                }
            }
        }
        Ok(entries)
    }
}

impl Default for FilesystemMcp {
    fn default() -> Self {
        Self::new()
    }
}

pub fn filesystem() -> FilesystemMcp {
    FilesystemMcp::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::fs::File;

    #[test]
    fn test_read_write() {
        let fs = FilesystemMcp::new();
        let path = std::path::Path::new("/tmp/apohara_test.txt");
        fs.write(path, "test content").unwrap();

        let content = fs.read(path).unwrap();
        assert!(content.contains("test content"));

        std::fs::remove_file(path).ok();
    }
}