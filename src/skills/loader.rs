use std::path::Path;
use std::fs;

pub struct SkillsLoader;

#[derive(Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub path: String,
    pub description: Option<String>,
}

impl SkillsLoader {
    pub fn new() -> Self {
        SkillsLoader
    }

    pub fn load_from_directory(&self, dir: &Path) -> Result<Vec<Skill>, std::io::Error> {
        let mut skills = Vec::new();

        if dir.is_dir() {
            for entry in fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_dir() {
                    let name = path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("unknown")
                        .to_string();

                    skills.push(Skill {
                        name,
                        path: path.to_string_lossy().to_string(),
                        description: None,
                    });
                }
            }
        }

        Ok(skills)
    }

    pub fn load_all(&self, directories: &[String]) -> Vec<Skill> {
        let mut all_skills = Vec::new();

        for dir_str in directories {
            let path = Path::new(dir_str);
            if let Ok(skills) = self.load_from_directory(path) {
                all_skills.extend(skills);
            }
        }

        all_skills
    }
}

impl Default for SkillsLoader {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_load_from_directory() {
        let loader = SkillsLoader::new();
        // Test with non-existent directory should return empty
        let result = loader.load_from_directory(Path::new("/nonexistent"));
        assert!(result.is_ok());
    }
}