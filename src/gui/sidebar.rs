use eframe::egui;

use crate::types::{Conflict, MasterEnvFile, PortInfo};

pub fn render(
    ui: &mut egui::Ui,
    selected_repo: &mut Option<usize>,
    masterenv: &MasterEnvFile,
    conflicts: &[Conflict],
    port_infos: &[PortInfo],
    show_conflicts: &mut bool,
) {
    ui.heading("Repos");
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        for (idx, section) in masterenv.sections.iter().enumerate() {
            let repo_conflicts = count_repo_conflicts(&section.repo_name, conflicts);
            let repo_port_issues = count_repo_port_issues(&section.repo_name, port_infos);
            let var_count = section.variables.len();

            let label = if repo_conflicts > 0 || repo_port_issues > 0 {
                format!(
                    "{} ({} vars) {}{}",
                    section.repo_name,
                    var_count,
                    if repo_conflicts > 0 {
                        format!(" {} conflict(s)", repo_conflicts)
                    } else {
                        String::new()
                    },
                    if repo_port_issues > 0 {
                        format!(" {} port(s)", repo_port_issues)
                    } else {
                        String::new()
                    },
                )
            } else {
                format!("{} ({} vars)", section.repo_name, var_count)
            };

            let is_selected = *selected_repo == Some(idx);
            let response = ui.selectable_label(is_selected, &label);

            if repo_conflicts > 0 {
                ui.colored_label(
                    egui::Color32::from_rgb(230, 160, 50),
                    format!("  {} conflict(s)", repo_conflicts),
                );
            }
            if repo_port_issues > 0 {
                ui.colored_label(
                    egui::Color32::from_rgb(220, 80, 80),
                    format!("  {} port(s) occupied", repo_port_issues),
                );
            }

            if response.clicked() {
                *selected_repo = Some(idx);
            }
        }

        ui.separator();

        let total_conflicts = conflicts.len();
        let total_port_issues = port_infos.iter().filter(|p| p.occupied).count();

        if total_conflicts > 0 || total_port_issues > 0 {
            let conflict_label = format!(
                "Show conflicts ({})",
                total_conflicts + total_port_issues
            );
            if ui
                .selectable_label(*show_conflicts, conflict_label)
                .clicked()
            {
                *show_conflicts = !*show_conflicts;
            }
        }

        ui.separator();

        if ui
            .selectable_label(selected_repo.is_none(), "All repos")
            .clicked()
        {
            *selected_repo = None;
        }
    });
}

fn count_repo_conflicts(repo_name: &str, conflicts: &[Conflict]) -> usize {
    conflicts
        .iter()
        .filter(|c| c.sources.iter().any(|(name, _)| name == repo_name))
        .count()
}

fn count_repo_port_issues(repo_name: &str, port_infos: &[PortInfo]) -> usize {
    port_infos
        .iter()
        .filter(|p| p.occupied && p.repo_name == repo_name)
        .count()
}
