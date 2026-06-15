use eframe::egui;

use crate::types::PortInfo;

pub fn render_ports_summary(
    ui: &mut egui::Ui,
    port_infos: &[PortInfo],
    system_occupied_ports: &[u16],
) {
    if port_infos.is_empty() && system_occupied_ports.is_empty() {
        return;
    }

    ui.collapsing("Port Status", |ui| {
        if !port_infos.is_empty() {
            egui::Grid::new("ports_grid")
                .num_columns(4)
                .spacing([12.0, 4.0])
                .striped(true)
                .show(ui, |ui| {
                    ui.strong("Variable");
                    ui.strong("Port");
                    ui.strong("Repo");
                    ui.strong("Status");
                    ui.end_row();

                    for info in port_infos {
                        ui.label(&info.variable_key);
                        ui.label(info.port.to_string());
                        ui.label(&info.repo_name);

                        if info.occupied {
                            ui.colored_label(
                                egui::Color32::from_rgb(220, 80, 80),
                                "OCCUPIED",
                            );
                        } else {
                            ui.colored_label(
                                egui::Color32::from_rgb(100, 200, 100),
                                "FREE",
                            );
                        }
                        ui.end_row();
                    }
                });
        }

        if !system_occupied_ports.is_empty() {
            ui.add_space(8.0);
            ui.label("System occupied ports:");
            let display = system_occupied_ports
                .iter()
                .map(|p| p.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            ui.colored_label(egui::Color32::from_rgb(180, 140, 140), display);
        }
    });
}
