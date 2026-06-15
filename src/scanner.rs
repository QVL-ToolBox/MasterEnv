use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::config::{self, AppConfig};
use crate::types::{RepoScan, ScannedVariable, VarFormat};

pub fn scan_repos(project_path: &Path, config: &AppConfig) -> Vec<RepoScan> {
    let mut scans = Vec::new();

    let entries = match fs::read_dir(project_path) {
        Ok(e) => e,
        Err(_) => return scans,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let dir_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n.to_string(),
            None => continue,
        };

        if config::is_ignored(&dir_name, config) {
            continue;
        }

        let variables = dedup_repo_variables(scan_directory_recursive(&path, config));
        if !variables.is_empty() {
            scans.push(RepoScan {
                name: dir_name,
                path,
                variables,
            });
        }
    }

    scans.sort_by(|a, b| a.name.cmp(&b.name));
    scans
}

fn dedup_repo_variables(variables: Vec<ScannedVariable>) -> Vec<ScannedVariable> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    let mut result: Vec<ScannedVariable> = Vec::new();

    for var in variables {
        let lower_key = var.key.to_lowercase();
        if let Some(&idx) = seen.get(&lower_key) {
            if var.format == VarFormat::Env {
                result[idx] = var;
            }
        } else {
            seen.insert(lower_key, result.len());
            result.push(var);
        }
    }

    result
}

fn scan_directory_recursive(dir: &Path, config: &AppConfig) -> Vec<ScannedVariable> {
    let mut variables = Vec::new();

    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return variables,
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if path.is_dir() {
            let dir_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if !config::is_ignored(dir_name, config) {
                variables.extend(scan_directory_recursive(&path, config));
            }
            continue;
        }

        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };

        if config::is_config_file(file_name, config) {
            if let Ok(vars) = extract_variables_from_file(&path) {
                variables.extend(vars);
            }
        }
    }

    variables
}

fn detect_file_format(path: &Path) -> FileFormat {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    match ext {
        "toml" => FileFormat::Toml,
        "yaml" | "yml" => FileFormat::Yaml,
        _ => FileFormat::Env,
    }
}

#[derive(PartialEq)]
enum FileFormat {
    Env,
    Toml,
    Yaml,
}

fn extract_variables_from_file(path: &Path) -> Result<Vec<ScannedVariable>, std::io::Error> {
    let content = fs::read_to_string(path)?;
    let format = detect_file_format(path);

    match format {
        FileFormat::Yaml => extract_yaml_variables(&content, path),
        _ => extract_kv_variables(&content, path, format == FileFormat::Toml),
    }
}

fn extract_kv_variables(
    content: &str,
    path: &Path,
    is_toml: bool,
) -> Result<Vec<ScannedVariable>, std::io::Error> {
    let mut variables = Vec::new();

    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
            continue;
        }

        if let Some(eq_pos) = trimmed.find('=') {
            let key = trimmed[..eq_pos].trim().to_string();
            let raw_value = trimmed[eq_pos + 1..].trim().to_string();

            if key.is_empty() || key.contains(' ') && !is_toml {
                continue;
            }

            if raw_value.starts_with('[') || raw_value.starts_with('{') {
                continue;
            }

            let (value, var_format) = if is_toml {
                parse_toml_value(&raw_value)
            } else {
                parse_env_value(&raw_value)
            };

            variables.push(ScannedVariable {
                key,
                value,
                file_path: path.to_path_buf(),
                line_number: idx + 1,
                format: var_format,
            });
        }
    }

    Ok(variables)
}

fn extract_yaml_variables(
    content: &str,
    path: &Path,
) -> Result<Vec<ScannedVariable>, std::io::Error> {
    let mut variables = Vec::new();

    for (idx, line) in content.lines().enumerate() {
        let trimmed = line.trim();

        if trimmed.is_empty()
            || trimmed.starts_with('#')
            || trimmed.starts_with("---")
        {
            continue;
        }

        let line_clean = trimmed.trim_start_matches('-').trim();
        if line_clean.is_empty() {
            continue;
        }

        let Some(colon_pos) = line_clean.find(':') else {
            continue;
        };

        let key = line_clean[..colon_pos].trim().to_string();
        let raw_value = line_clean[colon_pos + 1..].trim().to_string();

        if key.is_empty() || key.contains(' ') {
            continue;
        }

        if raw_value.is_empty()
            || raw_value.starts_with('[')
            || raw_value.starts_with('{')
        {
            continue;
        }

        let value = raw_value
            .trim_matches('"')
            .trim_matches('\'')
            .to_string();

        variables.push(ScannedVariable {
            key,
            value,
            file_path: path.to_path_buf(),
            line_number: idx + 1,
            format: VarFormat::Yaml,
        });
    }

    Ok(variables)
}

fn parse_toml_value(raw: &str) -> (String, VarFormat) {
    let trimmed = raw.trim();
    if (trimmed.starts_with('"') && trimmed.ends_with('"'))
        || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
    {
        let unquoted = &trimmed[1..trimmed.len() - 1];
        (unquoted.to_string(), VarFormat::TomlQuoted)
    } else {
        (trimmed.to_string(), VarFormat::Toml)
    }
}

fn parse_env_value(raw: &str) -> (String, VarFormat) {
    let trimmed = raw.trim();
    if (trimmed.starts_with('"') && trimmed.ends_with('"'))
        || (trimmed.starts_with('\'') && trimmed.ends_with('\''))
    {
        let unquoted = &trimmed[1..trimmed.len() - 1];
        (unquoted.to_string(), VarFormat::Env)
    } else {
        (trimmed.to_string(), VarFormat::Env)
    }
}
