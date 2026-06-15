mod config;
mod gui;
mod masterenv_file;
mod ownership;
mod ports;
mod scanner;
mod sync;
mod types;

use std::env;
use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(name = "masterenv", version, about = "Environment variable manager for multi-repo projects")]
struct Cli {
    /// Open the full editor GUI
    #[arg(long)]
    edit: bool,

    /// Check ports only (no GUI, stdout output)
    #[arg(long)]
    check: bool,

    /// Project root path (defaults to parent of MasterEnv directory)
    #[arg(short, long)]
    path: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    let cwd = env::current_dir().expect("Failed to get current directory");

    let (project_path, config_dir) = match &cli.path {
        Some(p) => {
            let project = PathBuf::from(p);
            (project, cwd)
        }
        None => {
            let project = cwd
                .parent()
                .expect("MasterEnv must be inside a project directory (not at filesystem root)")
                .to_path_buf();
            (project, cwd)
        }
    };

    if !project_path.exists() {
        eprintln!("Error: path {} does not exist.", project_path.display());
        std::process::exit(1);
    }

    println!("Project root: {}", project_path.display());
    let config = config::load_config(&config_dir);

    println!("Scanning repos in {}...", project_path.display());
    let repo_scans = scanner::scan_repos(&project_path, &config);
    println!("Found {} repo(s) with variables.", repo_scans.len());

    let masterenv_path = project_path.join(".masterenv");
    let masterenv = if masterenv_path.exists() {
        println!("Loading existing .masterenv...");
        let existing = masterenv_file::load(&masterenv_path);
        masterenv_file::merge_with_scans(&existing, &repo_scans)
    } else {
        println!("No .masterenv found, creating from scan...");
        masterenv_file::create_from_scans(&repo_scans)
    };

    let conflicts = ownership::detect_conflicts(&repo_scans);
    let port_infos = ports::check_ports(&masterenv);
    let system_ports = ports::get_system_occupied_ports();
    let occupied_count = port_infos.iter().filter(|p| p.occupied).count();

    if cli.check {
        print_check_report(&port_infos, &system_ports);
        return;
    }

    let has_issues = !conflicts.is_empty() || occupied_count > 0;

    if cli.edit || has_issues {
        if has_issues {
            println!(
                "{} conflict(s), {} occupied port(s) detected. Opening GUI...",
                conflicts.len(),
                occupied_count
            );
        } else {
            println!("Opening editor...");
        }

        gui::run(
            project_path,
            config,
            repo_scans,
            masterenv,
            conflicts,
            port_infos,
            system_ports,
        );
    } else {
        if let Err(e) = masterenv_file::save(&masterenv, &masterenv_path) {
            eprintln!("Error saving .masterenv: {e}");
            std::process::exit(1);
        }

        let updated = sync::sync_to_repos(&masterenv, &project_path, &config);
        println!("Saved .masterenv with {} section(s).", masterenv.sections.len());
        if updated.is_empty() {
            println!("All repos already in sync.");
        } else {
            println!("Updated {} file(s):", updated.len());
            for f in &updated {
                println!("  - {f}");
            }
        }
        println!("Done.");
    }
}

fn print_check_report(port_infos: &[types::PortInfo], system_ports: &[u16]) {
    println!("\n=== Port Check Report ===\n");

    if port_infos.is_empty() {
        println!("No port variables found in configuration.");
    } else {
        for info in port_infos {
            let status = if info.occupied { "OCCUPIED" } else { "FREE" };
            println!(
                "  {} = {} ({}) [{}]",
                info.variable_key, info.port, info.repo_name, status
            );
        }
    }

    println!("\nSystem occupied ports:");
    if system_ports.is_empty() {
        println!("  (none detected)");
    } else {
        let display = system_ports
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(", ");
        println!("  {display}");
    }
}
