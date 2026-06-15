use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ScannedVariable {
    pub key: String,
    pub value: String,
    pub file_path: PathBuf,
    pub line_number: usize,
    pub format: VarFormat,
}

#[derive(Debug, Clone, PartialEq)]
pub enum VarFormat {
    Env,
    Toml,
    TomlQuoted,
    Yaml,
}

#[derive(Debug, Clone)]
pub struct RepoScan {
    pub name: String,
    pub path: PathBuf,
    pub variables: Vec<ScannedVariable>,
}

#[derive(Debug, Clone)]
pub struct MasterEnvSection {
    pub repo_name: String,
    pub variables: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct MasterEnvFile {
    pub sections: Vec<MasterEnvSection>,
}

#[derive(Debug, Clone)]
pub struct Conflict {
    pub key: String,
    pub sources: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub enum ConflictResolution {
    ChooseSource(usize),
    CustomValue(String),
}

#[derive(Debug, Clone)]
pub struct PortInfo {
    pub port: u16,
    pub variable_key: String,
    pub repo_name: String,
    pub occupied: bool,
}
