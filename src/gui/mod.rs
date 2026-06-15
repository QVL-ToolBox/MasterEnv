pub mod conflicts;
pub mod editor;
pub mod ports_panel;
pub mod sidebar;

use std::path::PathBuf;

use eframe::egui;

use crate::config::AppConfig;
use crate::masterenv_file;
use crate::ownership;
use crate::ports;
use crate::sync;
use crate::types::{Conflict, ConflictResolution, MasterEnvFile, PortInfo, RepoScan};

pub struct MasterEnvApp {
    project_path: PathBuf,
    config: AppConfig,
    repo_scans: Vec<RepoScan>,
    masterenv: MasterEnvFile,
    conflicts: Vec<Conflict>,
    conflict_resolutions: Vec<Option<ConflictResolution>>,
    custom_value_buffers: Vec<String>,
    port_infos: Vec<PortInfo>,
    system_occupied_ports: Vec<u16>,
    selected_repo: Option<usize>,
    status_message: Option<(String, StatusKind)>,
    dirty: bool,
    show_conflicts: bool,
}

#[derive(Clone)]
pub enum StatusKind {
    Success,
    Error,
    Info,
}

impl MasterEnvApp {
    pub fn new(
        project_path: PathBuf,
        config: AppConfig,
        repo_scans: Vec<RepoScan>,
        masterenv: MasterEnvFile,
        conflicts: Vec<Conflict>,
        port_infos: Vec<PortInfo>,
        system_occupied_ports: Vec<u16>,
    ) -> Self {
        let conflict_count = conflicts.len();
        let has_port_issues = port_infos.iter().any(|p| p.occupied);
        let custom_value_buffers = conflicts
            .iter()
            .map(|_| String::new())
            .collect();

        Self {
            project_path,
            config,
            repo_scans,
            masterenv,
            conflicts,
            conflict_resolutions: vec![None; conflict_count],
            custom_value_buffers,
            port_infos,
            system_occupied_ports,
            selected_repo: None,
            status_message: None,
            dirty: false,
            show_conflicts: conflict_count > 0 || has_port_issues,
        }
    }

    fn save_and_sync(&mut self) {
        ownership::apply_resolutions(
            &mut self.masterenv,
            &self.conflicts,
            &self.conflict_resolutions,
        );

        let masterenv_path = self.project_path.join(".masterenv");
        match masterenv_file::save(&self.masterenv, &masterenv_path) {
            Ok(()) => {
                let updated = sync::sync_to_repos(
                    &self.masterenv,
                    &self.project_path,
                    &self.config,
                );
                let msg = if updated.is_empty() {
                    "Saved. All repos already in sync.".to_string()
                } else {
                    format!("Saved and synced {} file(s).", updated.len())
                };
                self.status_message = Some((msg, StatusKind::Success));
                self.dirty = false;
                self.conflicts.clear();
                self.conflict_resolutions.clear();
                self.custom_value_buffers.clear();
                self.show_conflicts = false;
            }
            Err(e) => {
                self.status_message =
                    Some((format!("Error saving: {e}"), StatusKind::Error));
            }
        }
    }

    fn refresh_ports(&mut self) {
        self.port_infos = ports::check_ports(&self.masterenv);
        self.system_occupied_ports = ports::get_system_occupied_ports();
    }

    fn rescan(&mut self) {
        self.repo_scans =
            crate::scanner::scan_repos(&self.project_path, &self.config);

        let masterenv_path = self.project_path.join(".masterenv");
        self.masterenv = if masterenv_path.exists() {
            let existing = masterenv_file::load(&masterenv_path);
            masterenv_file::merge_with_scans(&existing, &self.repo_scans)
        } else {
            masterenv_file::create_from_scans(&self.repo_scans)
        };

        self.conflicts =
            ownership::detect_conflicts(&self.repo_scans);
        let conflict_count = self.conflicts.len();
        self.conflict_resolutions = vec![None; conflict_count];
        self.custom_value_buffers = self.conflicts.iter().map(|_| String::new()).collect();
        self.refresh_ports();
        self.show_conflicts =
            !self.conflicts.is_empty() || self.port_infos.iter().any(|p| p.occupied);
        self.status_message = Some(("Rescan complete.".into(), StatusKind::Info));
    }
}

impl eframe::App for MasterEnvApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("MasterEnv");
                ui.separator();

                if ui.button("Rescan").clicked() {
                    self.rescan();
                }

                if ui.button("Refresh Ports").clicked() {
                    self.refresh_ports();
                }

                let can_save = !self.show_conflicts
                    || self
                        .conflict_resolutions
                        .iter()
                        .all(|r| r.is_some());

                if ui
                    .add_enabled(can_save, egui::Button::new("Save & Sync"))
                    .clicked()
                {
                    self.save_and_sync();
                }

                if let Some((ref msg, ref kind)) = self.status_message {
                    let color = match kind {
                        StatusKind::Success => egui::Color32::from_rgb(100, 220, 100),
                        StatusKind::Error => egui::Color32::from_rgb(220, 80, 80),
                        StatusKind::Info => egui::Color32::from_rgb(140, 180, 220),
                    };
                    ui.separator();
                    ui.colored_label(color, msg);
                }
            });
        });

        egui::SidePanel::left("sidebar")
            .resizable(true)
            .default_width(200.0)
            .show(ctx, |ui| {
                sidebar::render(
                    ui,
                    &mut self.selected_repo,
                    &self.masterenv,
                    &self.conflicts,
                    &self.port_infos,
                    &mut self.show_conflicts,
                );
            });

        if self.show_conflicts
            && (!self.conflicts.is_empty()
                || self.port_infos.iter().any(|p| p.occupied))
        {
            egui::TopBottomPanel::bottom("conflicts_panel")
                .resizable(true)
                .default_height(250.0)
                .show(ctx, |ui| {
                    conflicts::render(
                        ui,
                        &self.conflicts,
                        &mut self.conflict_resolutions,
                        &mut self.custom_value_buffers,
                        &self.port_infos,
                        &self.system_occupied_ports,
                        &mut self.masterenv,
                        &mut self.dirty,
                    );
                });
        }

        egui::CentralPanel::default().show(ctx, |ui| {
            ports_panel::render_ports_summary(
                ui,
                &self.port_infos,
                &self.system_occupied_ports,
            );
            ui.separator();
            editor::render(
                ui,
                &mut self.masterenv,
                self.selected_repo,
                &self.port_infos,
                &self.system_occupied_ports,
                &mut self.dirty,
            );
        });
    }
}

pub fn run(
    project_path: PathBuf,
    config: AppConfig,
    repo_scans: Vec<RepoScan>,
    masterenv: MasterEnvFile,
    conflicts: Vec<Conflict>,
    port_infos: Vec<PortInfo>,
    system_occupied_ports: Vec<u16>,
) {
    let app = MasterEnvApp::new(
        project_path,
        config,
        repo_scans,
        masterenv,
        conflicts,
        port_infos,
        system_occupied_ports,
    );

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "MasterEnv",
        options,
        Box::new(|_cc| Ok(Box::new(app))),
    ) {
        eprintln!("Failed to start GUI: {e}");
    }
}
