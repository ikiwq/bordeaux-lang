use std::{fs, path::PathBuf};

use serde::Deserialize;

#[derive(Deserialize)]
pub struct Project {
    pub name: String,
    pub description: Option<String>,
    pub version: String,
    pub author: Option<String>,
}

impl Project {
    pub fn from_dir(path: PathBuf) -> Self {
        let project_file = fs::read_to_string(path.join("project.toml"))
            .expect("Directory is not a Bordeaux project.");
        return toml::from_str(&project_file).expect("Invalid Bordeaux project");
    }
}
