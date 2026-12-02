mod config;
mod experiment;
mod model;
mod report;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use config::Config;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = env::args_os().skip(1);
    let config_path = arguments.next();
    if config_path.as_deref() == Some(std::ffi::OsStr::new("--help")) {
        println!("Usage: cargo run --release -- [config.toml] [output-directory]");
        println!("Defaults: config/demo.toml results/demo");
        return Ok(());
    }
    let config_path = PathBuf::from(config_path.unwrap_or_else(|| "config/demo.toml".into()));
    let output = PathBuf::from(arguments.next().unwrap_or_else(|| "results/demo".into()));
    if arguments.next().is_some() {
        return Err("Expected a configuration path and an output directory. See --help.".into());
    }

    let source = fs::read_to_string(&config_path)?;
    let config: Config = toml::from_str(&source)?;
    config.validate()?;
    fs::create_dir_all(&output)?;
    let rows = experiment::run(&config, &output)?;
    report::write(&config, &rows, &output)?;
    fs::write(output.join("run_config.toml"), source)?;

    println!("{}", config.data_source);
    println!(
        "{} simulated days per scenario · seed {}",
        config.replications, config.seed
    );
    for row in rows {
        let wait = row
            .wait
            .map(|estimate| format!("{:.2} min", estimate.mean))
            .unwrap_or_else(|| "unavailable".into());
        println!(
            "{} {:<18} mean daily wait: {wait}",
            row.scenario.id(),
            row.scenario.label()
        );
    }
    println!(
        "Report and charts: {}",
        output.join("report.html").display()
    );
    Ok(())
}
