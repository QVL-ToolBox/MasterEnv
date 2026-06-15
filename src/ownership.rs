use crate::types::{Conflict, ConflictResolution, MasterEnvFile, MasterEnvSection, RepoScan};

/// No automatic conflict detection — same key with different values
/// means each repo has its own independent variable.
/// Only returns conflicts if explicitly needed in the future.
pub fn detect_conflicts(_scans: &[RepoScan]) -> Vec<Conflict> {
    Vec::new()
}

pub fn apply_resolutions(
    masterenv: &mut MasterEnvFile,
    conflicts: &[Conflict],
    resolutions: &[Option<ConflictResolution>],
) {
    for (conflict, resolution) in conflicts.iter().zip(resolutions.iter()) {
        let (owner_repo, resolved_value) = match resolution {
            Some(ConflictResolution::ChooseSource(idx)) => {
                match conflict.sources.get(*idx) {
                    Some((repo, value)) => (repo.clone(), value.clone()),
                    None => continue,
                }
            }
            Some(ConflictResolution::CustomValue(v)) => {
                let repo = conflict
                    .sources
                    .first()
                    .map(|(r, _)| r.clone())
                    .unwrap_or_default();
                (repo, v.clone())
            }
            None => continue,
        };

        for section in &mut masterenv.sections {
            section.variables.retain(|(k, _)| k != &conflict.key);
        }

        let owner_section = masterenv
            .sections
            .iter_mut()
            .find(|s| s.repo_name == owner_repo);

        match owner_section {
            Some(section) => {
                section
                    .variables
                    .push((conflict.key.clone(), resolved_value));
            }
            None => {
                masterenv.sections.push(MasterEnvSection {
                    repo_name: owner_repo,
                    variables: vec![(conflict.key.clone(), resolved_value)],
                });
            }
        }
    }

    masterenv.sections.retain(|s| !s.variables.is_empty());
}
