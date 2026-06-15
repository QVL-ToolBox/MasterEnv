use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::Path;

use crate::types::{MasterEnvFile, MasterEnvSection, RepoScan};

const SECTION_SEPARATOR: &str = "#######";

pub fn load(path: &Path) -> MasterEnvFile {
    let content = match fs::read_to_string(path) {
        Ok(c) => c,
        Err(_) => return MasterEnvFile::default(),
    };

    parse(&content)
}

pub fn parse(content: &str) -> MasterEnvFile {
    let mut sections = Vec::new();
    let mut current_section: Option<MasterEnvSection> = None;

    for line in content.lines() {
        let trimmed = line.trim();

        if trimmed.starts_with(SECTION_SEPARATOR) && trimmed.ends_with(SECTION_SEPARATOR) {
            if let Some(section) = current_section.take() {
                if !section.variables.is_empty() {
                    sections.push(section);
                }
            }

            let repo_name = trimmed
                .trim_start_matches(SECTION_SEPARATOR)
                .trim_end_matches(SECTION_SEPARATOR)
                .trim()
                .to_string();

            if !repo_name.is_empty() {
                current_section = Some(MasterEnvSection {
                    repo_name,
                    variables: Vec::new(),
                });
            }
            continue;
        }

        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if let Some(eq_pos) = trimmed.find('=') {
            let key = trimmed[..eq_pos].trim().to_string();
            let value = trimmed[eq_pos + 1..].trim().to_string();

            if !key.is_empty() {
                if let Some(ref mut section) = current_section {
                    section.variables.push((key, value));
                }
            }
        }
    }

    if let Some(section) = current_section {
        if !section.variables.is_empty() {
            sections.push(section);
        }
    }

    MasterEnvFile { sections }
}

/// Build .masterenv from scan results.
///
/// - Same key + same value across repos → deduplicated, kept in the first repo only
/// - Same key + different values → each repo keeps its own value in its section
pub fn create_from_scans(scans: &[RepoScan]) -> MasterEnvFile {
    let mut key_occurrences: HashMap<String, Vec<(String, String)>> = HashMap::new();

    for scan in scans {
        let mut repo_seen = HashSet::new();
        for var in &scan.variables {
            if repo_seen.insert(var.key.clone()) {
                key_occurrences
                    .entry(var.key.clone())
                    .or_default()
                    .push((scan.name.clone(), var.value.clone()));
            }
        }
    }

    let mut repo_vars: HashMap<String, Vec<(String, String)>> = HashMap::new();

    for (key, occurrences) in &key_occurrences {
        let all_same_value = occurrences.len() <= 1
            || occurrences.iter().all(|(_, v)| v == &occurrences[0].1);

        if all_same_value {
            let (repo, value) = &occurrences[0];
            repo_vars
                .entry(repo.clone())
                .or_default()
                .push((key.clone(), value.clone()));
        } else {
            for (repo, value) in occurrences {
                repo_vars
                    .entry(repo.clone())
                    .or_default()
                    .push((key.clone(), value.clone()));
            }
        }
    }

    let mut sections = Vec::new();
    for scan in scans {
        if let Some(mut vars) = repo_vars.remove(&scan.name) {
            sort_variables(&mut vars);
            if !vars.is_empty() {
                sections.push(MasterEnvSection {
                    repo_name: scan.name.clone(),
                    variables: vars,
                });
            }
        }
    }

    MasterEnvFile { sections }
}

fn sort_variables(vars: &mut Vec<(String, String)>) {
    vars.sort_by(|a, b| {
        let pa = var_sort_priority(&a.0);
        let pb = var_sort_priority(&b.0);
        pa.cmp(&pb).then(a.0.cmp(&b.0))
    });
}

fn var_sort_priority(key: &str) -> u8 {
    let lower = key.to_lowercase();
    if lower == "port" || lower.ends_with("_port") {
        0
    } else if lower.contains("url") || lower.contains("uri") || lower.contains("host") {
        1
    } else {
        2
    }
}

pub fn save(masterenv: &MasterEnvFile, path: &Path) -> Result<(), std::io::Error> {
    let content = serialize(masterenv);
    fs::write(path, content)
}

pub fn serialize(masterenv: &MasterEnvFile) -> String {
    let mut lines = Vec::new();

    for (idx, section) in masterenv.sections.iter().enumerate() {
        if idx > 0 {
            lines.push(String::new());
        }
        lines.push(format!(
            "{} {} {}",
            SECTION_SEPARATOR, section.repo_name, SECTION_SEPARATOR
        ));

        for (key, value) in &section.variables {
            lines.push(format!("{}={}", key, value));
        }
    }

    let mut result = lines.join("\n");
    result.push('\n');
    result
}

pub fn merge_with_scans(existing: &MasterEnvFile, scans: &[RepoScan]) -> MasterEnvFile {
    let mut global_keys: HashSet<String> = HashSet::new();
    for section in &existing.sections {
        for (key, _) in &section.variables {
            global_keys.insert(key.clone());
        }
    }

    let mut merged = existing.clone();

    let fresh = create_from_scans(scans);
    for fresh_section in &fresh.sections {
        for (key, value) in &fresh_section.variables {
            if global_keys.contains(key) {
                continue;
            }
            global_keys.insert(key.clone());

            let section = merged
                .sections
                .iter_mut()
                .find(|s| s.repo_name == fresh_section.repo_name);

            match section {
                Some(section) => {
                    section.variables.push((key.clone(), value.clone()));
                }
                None => {
                    merged.sections.push(MasterEnvSection {
                        repo_name: fresh_section.repo_name.clone(),
                        variables: vec![(key.clone(), value.clone())],
                    });
                }
            }
        }
    }

    merged
}
