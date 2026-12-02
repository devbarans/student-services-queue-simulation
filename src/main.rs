use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use student_services_queue_simulation::{config::Config, demo, experiment, report};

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
        println!("       cargo run --release -- --demo PEAK_ARRIVALS REGULAR_COUNTERS [output-directory]");
        println!("Defaults: config/demo.toml results/demo");
        return Ok(());
    }
    let (config, source) = if config_path.as_deref() == Some(std::ffi::OsStr::new("--demo")) {
        let rate = arguments
            .next()
            .and_then(|argument| argument.to_str()?.parse().ok())
            .ok_or("Provide a numeric peak arrivals rate. See --help.")?;
        let counters = arguments
            .next()
            .and_then(|argument| argument.to_str()?.parse().ok())
            .ok_or("Provide a whole number of regular counters. See --help.")?;
        let config = demo::config(rate, counters)
            .map_err(|error| format!("Invalid demonstration settings: {error}"))?;
        let source = toml::to_string_pretty(&config)?;
        (config, source)
    } else {
        let path = PathBuf::from(config_path.unwrap_or_else(|| "config/demo.toml".into()));
        let source = fs::read_to_string(path)?;
        let config: Config = toml::from_str(&source)?;
        (config, source)
    };
    let output = PathBuf::from(arguments.next().unwrap_or_else(|| "results/demo".into()));
    if arguments.next().is_some() {
        return Err("Unexpected arguments. See --help.".into());
    }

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
