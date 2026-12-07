use std::{fs, path::Path};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct Package {
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    pub author: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct Project {
    pub package: Package,
}

impl Project {
    pub fn from_dir(dir: &Path) -> Self {
        let path = dir.join("project.toml");
        let project_toml = fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("Cannot read {}: {e}", path.display()));

        toml::from_str(&project_toml)
            .unwrap_or_else(|e| panic!("Invalid project defined in {}: {e}", path.display()))
    }

    pub fn default(name: &str) {
        let proj = Project {
            package: Package {
                name: name.to_owned(),
                description: Some("A brief description of your project".to_string()),
                version: "0.0.1".to_string(),
                author: Some("Author name".to_string()),
            },
        };

        let root = Path::new(".").join(name);
        let src = root.join("src");

        fs::create_dir_all(&src)
            .unwrap_or_else(|e| panic!("Failed to create project {}: {e}", src.display()));

        let toml_str = toml::to_string_pretty(&proj)
            .unwrap_or_else(|e| panic!("Failed to create project: {e}"));
        let toml_path = root.join("project.toml");
        fs::write(&toml_path, toml_str)
            .unwrap_or_else(|e| panic!("Failed to create project {}: {e}", toml_path.display()));

        let main_path = src.join("main.bdx");
        let main_src = r#"fun main() {
    println("Hello, world!");
}
"#;
        fs::write(&main_path, main_src)
            .unwrap_or_else(|e| panic!("Failed to create project {}: {e}", main_path.display()));
    }
}
