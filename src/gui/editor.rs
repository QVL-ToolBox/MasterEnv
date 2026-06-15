use eframe::egui;

use crate::types::{MasterEnvFile, PortInfo};

pub fn render(
    ui: &mut egui::Ui,
    masterenv: &mut MasterEnvFile,
    selected_repo: Option<usize>,
    port_infos: &[PortInfo],
    system_occupied_ports: &[u16],
    dirty: &mut bool,
) {
    let sections_to_show: Vec<usize> = match selected_repo {
        Some(idx) => {
            if idx < masterenv.sections.len() {
                vec![idx]
            } else {
                vec![]
            }
        }
        None => (0..masterenv.sections.len()).collect(),
    };

    if sections_to_show.is_empty() {
        ui.centered_and_justified(|ui| {
            ui.label("No repo selected or no variables found.\nRun a rescan or select a repo.");
        });
        return;
    }

    egui::ScrollArea::vertical().show(ui, |ui| {
        for section_idx in sections_to_show {
            let repo_name = masterenv.sections[section_idx].repo_name.clone();

            ui.heading(&repo_name);
            ui.separator();

            let available_width = ui.available_width();
            let key_width = (available_width * 0.30).max(120.0);
            let status_width = 150.0;
            let value_width = (available_width - key_width - status_width - 60.0).max(200.0);

            egui::Grid::new(format!("editor_grid_{}", section_idx))
                .num_columns(3)
                .spacing([12.0, 6.0])
                .striped(true)
                .min_col_width(0.0)
                .show(ui, |ui| {
                    ui.add_sized([key_width, 20.0], egui::Label::new(
                        egui::RichText::new("Variable").strong(),
                    ));
                    ui.add_sized([value_width, 20.0], egui::Label::new(
                        egui::RichText::new("Value").strong(),
                    ));
                    ui.add_sized([status_width, 20.0], egui::Label::new(
                        egui::RichText::new("Status").strong(),
                    ));
                    ui.end_row();

                    let var_count = masterenv.sections[section_idx].variables.len();
                    for var_idx in 0..var_count {
                        let key = masterenv.sections[section_idx].variables[var_idx]
                            .0
                            .clone();
                        let value = masterenv.sections[section_idx].variables[var_idx]
                            .1
                            .clone();

                        ui.add_sized([key_width, 20.0], egui::Label::new(&key));

                        let mut edit_value = value.clone();
                        let response = ui.add_sized(
                            [value_width, 20.0],
                            egui::TextEdit::singleline(&mut edit_value),
                        );

                        if response.changed() {
                            masterenv.sections[section_idx].variables[var_idx].1 =
                                edit_value.clone();
                            *dirty = true;
                        }

                        render_status(
                            ui,
                            &key,
                            &edit_value,
                            port_infos,
                            system_occupied_ports,
                            status_width,
                        );
                        ui.end_row();
                    }
                });

            ui.add_space(16.0);
        }
    });
}

fn render_status(
    ui: &mut egui::Ui,
    key: &str,
    value: &str,
    port_infos: &[PortInfo],
    system_occupied_ports: &[u16],
    width: f32,
) {
    if !is_port_variable(key) {
        ui.add_sized([width, 20.0], egui::Label::new(""));
        return;
    }

    match value.parse::<u16>() {
        Ok(port) => {
            let occupied_in_scan = port_infos
                .iter()
                .any(|p| p.port == port && p.occupied);
            let occupied_in_system = system_occupied_ports.contains(&port);

            if occupied_in_scan || occupied_in_system {
                ui.add_sized(
                    [width, 20.0],
                    egui::Label::new(
                        egui::RichText::new(format!("Port {} occupied", port))
                            .color(egui::Color32::from_rgb(220, 80, 80)),
                    ),
                );
            } else {
                ui.add_sized(
                    [width, 20.0],
                    egui::Label::new(
                        egui::RichText::new(format!("Port {} free", port))
                            .color(egui::Color32::from_rgb(100, 200, 100)),
                    ),
                );
            }
        }
        Err(_) => {
            ui.add_sized(
                [width, 20.0],
                egui::Label::new(
                    egui::RichText::new("Not a valid port")
                        .color(egui::Color32::from_rgb(180, 180, 80)),
                ),
            );
        }
    }
}

fn is_port_variable(key: &str) -> bool {
    key.to_lowercase().contains("port")
}
