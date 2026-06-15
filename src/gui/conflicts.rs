use eframe::egui;

use crate::ports;
use crate::types::{Conflict, ConflictResolution, MasterEnvFile, PortInfo};

pub fn render(
    ui: &mut egui::Ui,
    conflicts: &[Conflict],
    resolutions: &mut [Option<ConflictResolution>],
    custom_buffers: &mut [String],
    port_infos: &[PortInfo],
    system_occupied_ports: &[u16],
    masterenv: &mut MasterEnvFile,
    dirty: &mut bool,
) {
    ui.heading("Conflict Resolution");
    ui.separator();

    let resolved_count = resolutions.iter().filter(|r| r.is_some()).count();
    let occupied_ports: Vec<&PortInfo> =
        port_infos.iter().filter(|p| p.occupied).collect();
    let total_issues = conflicts.len() + occupied_ports.len();

    ui.label(format!(
        "{} / {} issues resolved",
        resolved_count,
        total_issues
    ));
    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        if !conflicts.is_empty() {
            ui.strong("Variable Conflicts");
            ui.add_space(4.0);

            for (idx, conflict) in conflicts.iter().enumerate() {
                render_conflict(ui, idx, conflict, resolutions, custom_buffers);
                ui.add_space(8.0);
            }
        }

        if !occupied_ports.is_empty() {
            ui.separator();
            ui.strong("Occupied Ports");
            ui.add_space(4.0);

            for port_info in &occupied_ports {
                render_port_conflict(
                    ui,
                    port_info,
                    system_occupied_ports,
                    masterenv,
                    dirty,
                );
                ui.add_space(8.0);
            }
        }
    });
}

fn render_conflict(
    ui: &mut egui::Ui,
    idx: usize,
    conflict: &Conflict,
    resolutions: &mut [Option<ConflictResolution>],
    custom_buffers: &mut [String],
) {
    let status_icon = if resolutions[idx].is_some() {
        egui::Color32::from_rgb(100, 200, 100)
    } else {
        egui::Color32::from_rgb(230, 160, 50)
    };

    ui.horizontal(|ui| {
        ui.colored_label(status_icon, if resolutions[idx].is_some() { "[OK]" } else { "[!!]" });
        ui.strong(format!("{}/{} - {}", idx + 1, resolutions.len(), conflict.key));
    });

    ui.indent(format!("conflict_{}", idx), |ui| {
        for (source_idx, (repo, value)) in conflict.sources.iter().enumerate() {
            let is_selected = matches!(
                &resolutions[idx],
                Some(ConflictResolution::ChooseSource(i)) if *i == source_idx
            );

            if ui
                .radio(is_selected, format!("{} = {}", repo, value))
                .clicked()
            {
                resolutions[idx] = Some(ConflictResolution::ChooseSource(source_idx));
            }
        }

        let is_custom = matches!(&resolutions[idx], Some(ConflictResolution::CustomValue(_)));

        ui.horizontal(|ui| {
            if ui.radio(is_custom, "Custom:").clicked() {
                resolutions[idx] =
                    Some(ConflictResolution::CustomValue(custom_buffers[idx].clone()));
            }

            let response = ui.add(
                egui::TextEdit::singleline(&mut custom_buffers[idx]).desired_width(200.0),
            );

            if response.changed() && is_custom {
                resolutions[idx] =
                    Some(ConflictResolution::CustomValue(custom_buffers[idx].clone()));
            }
        });
    });
}

fn render_port_conflict(
    ui: &mut egui::Ui,
    port_info: &PortInfo,
    system_occupied_ports: &[u16],
    masterenv: &mut MasterEnvFile,
    dirty: &mut bool,
) {
    ui.horizontal(|ui| {
        ui.colored_label(
            egui::Color32::from_rgb(220, 80, 80),
            "[PORT]",
        );
        ui.strong(format!(
            "{} = {} (repo: {})",
            port_info.variable_key, port_info.port, port_info.repo_name
        ));
    });

    ui.indent(
        format!("port_{}_{}", port_info.repo_name, port_info.variable_key),
        |ui| {
            let current_value = find_current_value(
                masterenv,
                &port_info.repo_name,
                &port_info.variable_key,
            );

            let mut new_value = current_value.clone();
            ui.horizontal(|ui| {
                ui.label("New port:");
                let response = ui.add(
                    egui::TextEdit::singleline(&mut new_value).desired_width(100.0),
                );

                if response.changed() {
                    if let Ok(new_port) = new_value.parse::<u16>() {
                        if system_occupied_ports.contains(&new_port)
                            || ports::is_port_occupied(new_port)
                        {
                            ui.colored_label(
                                egui::Color32::from_rgb(220, 80, 80),
                                format!("Port {} is occupied!", new_port),
                            );
                        } else {
                            ui.colored_label(
                                egui::Color32::from_rgb(100, 200, 100),
                                "Free",
                            );
                            set_value(
                                masterenv,
                                &port_info.repo_name,
                                &port_info.variable_key,
                                &new_value,
                            );
                            *dirty = true;
                        }
                    }
                }
            });

            let ports_display = system_occupied_ports
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(", ");

            if !ports_display.is_empty() {
                ui.colored_label(
                    egui::Color32::from_rgb(160, 160, 160),
                    format!("System occupied: {}", ports_display),
                );
            }
        },
    );
}

fn find_current_value(masterenv: &MasterEnvFile, repo: &str, key: &str) -> String {
    for section in &masterenv.sections {
        if section.repo_name == repo {
            for (k, v) in &section.variables {
                if k == key {
                    return v.clone();
                }
            }
        }
    }
    String::new()
}

fn set_value(masterenv: &mut MasterEnvFile, repo: &str, key: &str, value: &str) {
    for section in &mut masterenv.sections {
        if section.repo_name == repo {
            for (k, v) in &mut section.variables {
                if k == key {
                    *v = value.to_string();
                    return;
                }
            }
        }
    }
}
