use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Clone, Deserialize)]
pub struct AppConfig {
    pub config_files: Vec<String>,
    pub ignored_directories: Vec<String>,
    #[serde(default = "default_excluded_files")]
    pub excluded_files: Vec<String>,
}

fn default_excluded_files() -> Vec<String> {
    vec![
        "Cargo.toml".into(),
        "Cargo.lock".into(),
        "package.json".into(),
        "package-lock.json".into(),
        "go.mod".into(),
        "go.sum".into(),
        "pyproject.toml".into(),
        "poetry.lock".into(),
        "composer.json".into(),
        "composer.lock".into(),
        ".env.example".into(),
        ".env.sample".into(),
        ".env.template".into(),
        "app-config.toml".into(),
    ]
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            config_files: vec![".env".into(), ".toml".into(), ".yaml".into(), ".yml".into()],
            ignored_directories: vec![
                "target".into(),
                ".git".into(),
                "node_modules".into(),
                "MasterEnv".into(),
                "masterenv".into(),
                "Tools".into(),
            ],
            excluded_files: default_excluded_files(),
        }
    }
}

pub fn load_config(project_path: &Path) -> AppConfig {
    let config_path = project_path.join("app-config.toml");
    if !config_path.exists() {
        eprintln!(
            "Warning: {} not found, using defaults.",
            config_path.display()
        );
        return AppConfig::default();
    }

    match std::fs::read_to_string(&config_path) {
        Ok(content) => match toml::from_str(&content) {
            Ok(config) => config,
            Err(e) => {
                eprintln!("Warning: failed to parse app-config.toml: {e}");
                AppConfig::default()
            }
        },
        Err(e) => {
            eprintln!("Warning: failed to read app-config.toml: {e}");
            AppConfig::default()
        }
    }
}

pub fn is_config_file(file_name: &str, config: &AppConfig) -> bool {
    if config.excluded_files.iter().any(|f| f == file_name) {
        return false;
    }
    config
        .config_files
        .iter()
        .any(|ext| file_name.ends_with(ext))
}

pub fn is_ignored(dir_name: &str, config: &AppConfig) -> bool {
    config.ignored_directories.iter().any(|d| d == dir_name)
}
