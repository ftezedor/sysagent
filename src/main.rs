mod config;
mod logger;
mod command;
mod daemon;
mod client;
mod ai;
mod cache;
mod crypto;
mod config_builder;
mod prompt;
mod console;
mod os;
mod common;

use std::env;
use config::Config;
use logger::Logger;
use config_builder::ConfigBuilder;

fn print_version() {
    let package_version = include_str!("../tmp/sysagent_package_version.txt");
    let package_name = include_str!("../tmp/sysagent_package_name.txt");
    let build_time = include_str!("../tmp/sysagent_build_time.txt");
    println!("{} v{} ({})", package_name, package_version, build_time);
    println!("Copyright (c) 2026 Fabio Tezedor. All rights reserved.");
}

fn print_help() {
    println!("SysAgent - AI-powered system assistant");
    println!();
    println!("USAGE:");
    println!("  sysagent [OPTIONS] [COMMAND]");
    println!();
    println!("OPTIONS:");
    println!("  -c, --config FILE    Path to config file");
    println!("  --configure          Run interactive configuration wizard");
    println!("  -h, --help           Show this help message");
    println!("  -v, --version        Show version information");
    println!();
    println!("COMMANDS:");
    println!("  --daemon             Run as daemon");
    println!("  [COMMAND]            Run as client with the given command");
    println!();
    println!("CONFIG FILE LOCATIONS (in order):");
    println!("  1. Path specified with --config");
    println!("  2. ./sysagent.cfg");
    println!("  3. ~/.config/sysagent/sysagent.cfg");
    println!("  4. /etc/sysagent.cfg");
    println!();
    println!("CONFIG FILE FORMAT (TOML):");
    println!("  socket_path = \"/tmp/sysagent.sock\"");
    println!("  log_path = \"/var/log/sysagent.log\"");
    println!("  db_path = \"/tmp/sysagent.db\"");
    println!("  ai_platform = \"groq\"      # groq, openai, claude, local");
    println!("  ai_model = \"llama-3.1-8b-instant\"");
    println!("  ai_api_key = \"encrypted_key\"  # Will be encrypted by --configure");
    println!("  verbose = false");
    println!();
    println!("EXAMPLES:");
    println!("  sysagent --configure       # Run interactive setup");
    println!("  sysagent --daemon");
    println!("  sysagent --config /path/to/config.cfg --daemon");
    println!("  sysagent show top 5 cpu procs");
    println!("  sysagent \"what is the best way to check memory usage?\"");
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    
    // Check for configure flag
    if args.first().map(|s| s.as_str()) == Some("--configure") {
        let mut builder = ConfigBuilder::new();
        if let Err(e) = builder.run_interactive() {
            eprintln!("Error during configuration: {}", e);
            std::process::exit(1);
        }
        return;
    }
    
    // Parse command line arguments
    let mut config_path = None;
    let mut is_daemon = false;
    let mut is_console = false;
    let mut is_version = false;
    let mut command = Vec::new();
    
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--config" | "-c" => {
                if i + 1 < args.len() {
                    config_path = Some(args[i + 1].clone());
                    i += 2;
                } else {
                    eprintln!("Error: --config requires a path");
                    std::process::exit(1);
                }
            }
            "--help" | "-h" => {
                print_help();
                std::process::exit(0);
            }
            "--version" | "-v" => {
                is_version = true;
                i += 1;
            }
            "--console" => {
                is_console = true;
                i += 1;
            }
            "--daemon" => {
                is_daemon = true;
                i += 1;
            }
            _ => {
                command.push(args[i].clone());
                i += 1;
            }
        }
    }
    
    // Load configuration
    let config = match Config::load(config_path.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Error loading config: {}", e);
            eprintln!("\nRun 'sysagent --configure' to create a configuration file.");
            std::process::exit(1);
        }
    };
    
    // Initialize logger
    let logger = Logger::new(&config.log_path);

    if is_version {
        print_version();
        println!("--------------------------------");
        println!("config path: {}", config.config_path);
        println!("ai platform: {}", config.ai_platform);
        println!("ai model: {}", config.ai_model);
        return;
    }

    if is_console {
        // Console mode
        if let Err(e) = console::run(config, logger).await {
            eprintln!("[sysagent error]: {}", e);
            std::process::exit(1);
        }
        return;
    }
    
    if is_daemon {
        // Daemon mode
        logger.info("Starting sysagent daemon...");
        if let Err(e) = daemon::run(config, logger).await {
            eprintln!("[sysagentd error]: {}", e);
            std::process::exit(1);
        }
    } else {
        // Client mode
        let command_str = command.join(" ");
        if command_str.trim().is_empty() {
            print_help();
            return;
        }
        client::run(command_str, config, logger).await;
    }
}