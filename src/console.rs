use serde::{Deserialize, Serialize};
use std::io::{self, Write};
use std::sync::Arc;
use serde_json;

use crate::common::{Input, process_input, AgentResponse, InputType, InputSafety};

use crate::config::Config;
use crate::logger::Logger;
use crate::cache::Cache;
use crate::ai::AiClient;
use crate::print_version;
use crate::command::execute_command;

use tokio::net::UnixStream;

fn default_from_cache() -> bool {
    false
}


#[derive(Debug, Serialize, Deserialize)]
struct AiResponse {
    #[serde(rename = "unsafe")]
    is_unsafe: bool,
    #[serde(default = "default_from_cache")]
    from_cache: bool,
    output: String,
}

pub async fn run(config: Config, logger: Logger) -> Result<(), Box<dyn std::error::Error>> {

    let input_parser = Input::new();

    // let config_path = Some(String::from("./sysagent.cfg"));

    let config = Arc::new(config);
    let logger = Arc::new(logger);

    // Initialize cache
    logger.debug("Initializing cache...");
    let cache = Arc::new(Cache::new(&config.db_path).unwrap());
    logger.info("Cache initialized successfully");

    // Initialize AI client
    logger.debug(&format!("Initializing {} AI client...", config.ai_platform));
    let ai_client = Arc::new(AiClient::new(&config).unwrap());
    logger.info(&format!("AI client initialized: {} ({})", ai_client.name(), ai_client.model_name()));

    println!("Ai platform: {}", ai_client.name());
    println!("Ai model: {}", ai_client.model_name());
    println!("");
    print_version();
    println!("");
    println!("Welcome to sysagent console!");
    println!("");

    loop {
        // 1. Print prompt symbol and flush stdout so it displays immediately
        print!("> ");
        io::stdout().flush().unwrap();

        // 2. Read line from standard input
        let input = match read_from_stdio() {
            Ok(text) => text,
            Err(err) => {
                eprintln!("Error: {}", err);
                continue;
            }
        };

        if input.is_empty() {
            continue;
        }

        if input.starts_with("quit") || input.starts_with("halt") {
            println!("Did you mean 'exit'?");
            continue;
        }

        if input.starts_with("exit") {
            return Ok(());
        }


        let input_record = input_parser.parse(&input);

        let response = process_input(&input_record, &cache, &ai_client, &logger).await;

        if response.error.is_none() {

            handle_response(response, &logger);

            // let ai_response: AiResponse = serde_json::from_str(&response.output).unwrap();
            // // since response.output has no from_cache, a new AiResponse needs to bre cerated
            // let r = AiResponse {
            //     is_unsafe: ai_response.is_unsafe,
            //     from_cache: response.from_cache,
            //     output: ai_response.output,
            // };

            // println!(
            //     // "({})({}) {}",
            //     // if response.cached { "cached" } else { "AI" },
            //     // if response.safe { "safe" } else { "unsafe" },
            //     "{}",
            //     if response.output.is_none() { response.command.unwrap() } else { response.output.unwrap() }
            // );

        } else {
            eprintln!("Error: {}", response.error.unwrap_or("Unknown error".to_string()));
        }

    }
}


fn get_os_info() -> String {
    let info = os_info::get();
    format!("OS: {}\nVersion: {}\nBitness: {}\nArchitecture: {:?}\n", info.os_type(), info.version(), info.bitness(), info.architecture())
}

// fn get_command_prompt(input: &str, cache: &Arc<Cache>, ai_client: &Arc<AiClient>, logger: &Logger) -> String {

fn get_first_word(input: &str) -> Option<&str> {
    return input.trim().split_whitespace().next();
}

fn read_from_stdio() -> io::Result<String> {
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

async fn prompt_ai(input: &str, cache: &Arc<Cache>, ai_client: &Arc<AiClient>, logger: &Logger) -> Result<AgentResponse, Box<dyn std::error::Error>> {
    let input_record = Input::new().parse(input);
    match UnixStream::connect(&config.socket_path).await {
    Ok(_) => println!("sysagent daemon is running"),
    Err(_) => println!("sysagent daemon is not running"),
}
    let response = process_input(&input_record, cache, ai_client, logger).await;
    Ok(response)
}

async fn send_to_daemon(
    command: &str,
    config: &Config,
    logger: &Logger,
) -> Result<AgentResponse, String> {

    let mut stream = UnixStream::connect(&config.socket_path)
        .await
        .map_err(|error| format!("Failed to connect to daemon: {}", error))?;

    logger.debug("Connected to daemon");

    stream
        .write_all(command.as_bytes())
        .await
        .map_err(|error| format!("Failed to send request: {}", error))?;

    let mut buffer = vec![0u8; 4096];

    let size = stream
        .read(&mut buffer)
        .await
        .map_err(|error| format!("Failed to read daemon response: {}", error))?;

    logger.debug(&format!("Received {} bytes from daemon", size));

    let response = String::from_utf8_lossy(&buffer[..size]);

    serde_json::from_str::<AgentResponse>(&response)
        .map_err(|error| format!("Invalid daemon response: {}", error))
}


/**
 * Handle the response from the daemon.
 */
fn handle_response(response: AgentResponse, logger: &Logger) {
    if let Some(error) = response.error {
        eprintln!("Error: {}", error);
        logger.error(&format!("Console error: {}", error));
        return;
    }

    if let Some(output) = response.output {
        println!("{}", output);
        return;
    }

    match (response.safe, response.command) {
        (true, Some(command)) => execute_and_print(&command, logger),

        (false, Some(command)) => {
            println!("execute: {}", command);
        }

        (_, None) => {
            logger.warn("AI returned a response without output or command");
        }
    }
}

/**
 * Execute the command and print the output or error to the console.
 */
fn execute_and_print(command: &str, logger: &Logger) {
    println!("$ {}", command);
    // return;
    match execute_command(command, logger) {
        Ok(output) => {
            if !output.is_empty() {
                println!("{}", output);
            }
        }

        Err(error) => {
            eprintln!("Error: {}", error);
        }
    }
}