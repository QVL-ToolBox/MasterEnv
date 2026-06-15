use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::config::{self, AppConfig};
use crate::types::MasterEnvFile;

pub fn sync_to_repos(
    masterenv: &MasterEnvFile,
    project_path: &Path,
    config: &AppConfig,
) -> Vec<String> {
    let mut updated_files = Vec::new();

    let entries = match fs::read_dir(project_path) {
        Ok(e) => e,
        Err(_) => return updated_files,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }

        let dir_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("");

        if config::is_ignored(dir_name, config) {
            continue;
        }

        let var_map = build_repo_var_map(masterenv, dir_name);
        sync_directory_recursive(&path, &var_map, config, &mut updated_files);
    }

    updated_files
}

/// Build a variable map for a specific repo.
/// All sections contribute, but the repo's own section takes precedence.
fn build_repo_var_map(masterenv: &MasterEnvFile, repo_name: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();

    for section in &masterenv.sections {
        if section.repo_name == repo_name {
            continue;
        }
        for (key, value) in &section.variables {
            map.insert(key.clone(), value.clone());
        }
    }

    if let Some(own_section) = masterenv.sections.iter().find(|s| s.repo_name == repo_name) {
        for (key, value) in &own_section.variables {
            map.insert(key.clone(), value.clone());
        }
    }

    map
}

fn sync_directory_recursive(
    dir: &Path,
    var_map: &HashMap<String, String>,
    config: &AppConfig,
    updated_files: &mut Vec<String>,
) {
    let entries = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };

    for entry in entries.flatten() {
        let path = entry.path();

        if path.is_dir() {
            let dir_name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if !config::is_ignored(dir_name, config) {
                sync_directory_recursive(&path, var_map, config, updated_files);
            }
            continue;
        }

        let file_name = match path.file_name().and_then(|n| n.to_str()) {
            Some(n) => n,
            None => continue,
        };

        if config::is_config_file(file_name, config) {
            if sync_file(&path, var_map) {
                updated_files.push(path.display().to_string());
            }
        }
    }
}

enum SyncFormat {
    Env,
    Toml,
    Yaml,
}

fn detect_sync_format(path: &Path) -> SyncFormat {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    match ext {
        "toml" => SyncFormat::Toml,
        "yaml" | "yml" => SyncFormat::Yaml,
        _ => SyncFormat::Env,
    }
}

fn sync_file(path: &Path, var_map: &HashMap<String, String>) -> bool {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return false,
    };

    let format = detect_sync_format(path);

    let mut new_lines = Vec::new();
    let mut modified = false;

    for line in content.lines() {
        let new_line = match format {
            SyncFormat::Yaml => replace_yaml_line(line, var_map),
            SyncFormat::Toml => replace_kv_line(line, var_map, true),
            SyncFormat::Env => replace_kv_line(line, var_map, false),
        };
        if new_line != line {
            modified = true;
        }
        new_lines.push(new_line);
    }

    if modified {
        let new_content = new_lines.join("\n");
        let _ = fs::write(path, &new_content);
    }

    modified
}

fn replace_kv_line(line: &str, var_map: &HashMap<String, String>, is_toml: bool) -> String {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('[') {
        return line.to_string();
    }

    let Some(eq_pos) = trimmed.find('=') else {
        return line.to_string();
    };

    let key = trimmed[..eq_pos].trim();
    let Some(master_value) = var_map.get(key) else {
        return line.to_string();
    };

    let old_value_raw = trimmed[eq_pos + 1..].trim();
    let indent = &line[..line.len() - line.trim_start().len()];

    if is_toml {
        let is_quoted = (old_value_raw.starts_with('"') && old_value_raw.ends_with('"'))
            || (old_value_raw.starts_with('\'') && old_value_raw.ends_with('\''));

        if is_quoted {
            format!("{}{} = \"{}\"", indent, key, master_value)
        } else {
            format!("{}{} = {}", indent, key, master_value)
        }
    } else {
        format!("{}{}={}", indent, key, master_value)
    }
}

fn replace_yaml_line(line: &str, var_map: &HashMap<String, String>) -> String {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("---") {
        return line.to_string();
    }

    let clean = trimmed.trim_start_matches('-').trim();
    let Some(colon_pos) = clean.find(':') else {
        return line.to_string();
    };

    let key = clean[..colon_pos].trim();
    let old_value = clean[colon_pos + 1..].trim();

    if old_value.is_empty() {
        return line.to_string();
    }

    let Some(master_value) = var_map.get(key) else {
        return line.to_string();
    };

    let indent = &line[..line.len() - line.trim_start().len()];
    let prefix = if trimmed.starts_with('-') {
        "- "
    } else {
        ""
    };

    let is_quoted = (old_value.starts_with('"') && old_value.ends_with('"'))
        || (old_value.starts_with('\'') && old_value.ends_with('\''));

    if is_quoted {
        format!("{}{}{}: \"{}\"", indent, prefix, key, master_value)
    } else {
        format!("{}{}{}: {}", indent, prefix, key, master_value)
    }
}
