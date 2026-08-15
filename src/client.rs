use serde_json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;

use crate::command::execute_command;
use crate::common::AgentResponse;
use crate::config::Config;
use crate::logger::Logger;

pub async fn run(command: String, config: Config, logger: Logger) {
    if command.trim().is_empty() {
        return;
    }

    logger.debug(&format!("Client request: {}", command));

    match send_to_daemon(&command, &config, &logger).await {
        Ok(response) => handle_response(response, &logger),
        Err(error) => {
            logger.error(&format!("Daemon communication failed: {}", error));

            eprintln!("Warning: Daemon not running, executing directly");
            eprintln!("Start daemon with: sysagent --daemon");

            execute_and_print(&command, &logger);
        }
    }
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
        logger.error(&format!("Client error: {}", error));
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
            logger.warn("Daemon returned a response without output or command");
        }
    }
}

/**
 * Execute the command and print the output or error to the console.
 */
fn execute_and_print(command: &str, logger: &Logger) {
    // print!("Executing command: {} ... ", command);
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
