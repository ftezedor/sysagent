use crate::ai::AiClient;
use crate::cache::Cache;
use crate::command::{execute_command, extract_command};
use crate::common::{process_input, AgentResponse, ClientResponse, Input};
use crate::config::Config;
use crate::logger::Logger;
use serde_json;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixListener;

// #[derive(Debug, serde::Serialize, serde::Deserialize)]
// pub struct AgentResponse {
//     pub success: bool,
//     pub output: String,
//     pub error: Option<String>,
//     pub from_cache: bool,
// }

pub async fn run(config: Config, logger: Logger) -> Result<(), Box<dyn std::error::Error>> {
    logger.info(&format!("Socket path: {}", config.socket_path));
    logger.info(&format!("Log path: {}", config.log_path));
    logger.info(&format!("Database path: {}", config.db_path));
    logger.info(&format!("AI Platform: {}", config.ai_platform));

    // Initialize cache
    logger.debug("Initializing cache...");
    let cache = Arc::new(Cache::new(&config.db_path)?);
    logger.info("Cache initialized successfully");

    // Initialize AI client
    logger.debug(&format!("Initializing {} AI client...", config.ai_platform));
    let ai_client = Arc::new(AiClient::new(&config)?);
    logger.info(&format!(
        "AI client initialized: {} ({})",
        ai_client.name(),
        ai_client.model_name()
    ));

    // Remove stale socket file
    if std::path::Path::new(&config.socket_path).exists() {
        logger.debug(&format!("Removing stale socket: {}", config.socket_path));
        let _ = std::fs::remove_file(&config.socket_path);
    }

    // Create socket directory if it doesn't exist
    if let Some(parent) = PathBuf::from(&config.socket_path).parent() {
        if !parent.exists() {
            logger.debug(&format!("Creating socket directory: {:?}", parent));
            let _ = std::fs::create_dir_all(parent);
        }
    }

    let listener = UnixListener::bind(&config.socket_path)?;
    logger.info(&format!("Listening on {}", config.socket_path));

    // let input_parser = Arc::new(Input::new());

    // Set permissions on socket
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(metadata) = std::fs::metadata(&config.socket_path) {
            let mut perms = metadata.permissions();
            perms.set_mode(0o777);
            let _ = std::fs::set_permissions(&config.socket_path, perms);
        }
    }

    let config = Arc::new(config);
    let logger = Arc::new(logger);

    loop {
        let (mut stream, addr) = listener.accept().await?;
        logger.debug(&format!("New connection from: {:?}", addr));

        let cache = cache.clone();
        let ai_client = ai_client.clone();
        let config = config.clone();
        let logger = logger.clone();

        tokio::spawn(async move {
            let mut buf = [0u8; 4096];

            if let Ok(bytes_read) = stream.read(&mut buf).await {
                if bytes_read == 0 {
                    logger.debug("Connection closed (0 bytes read)");
                    return;
                }

                let input = String::from_utf8_lossy(&buf[..bytes_read]);
                let trimmed = input.trim();
                logger.debug(&format!("Received: {}", trimmed));

                let input_record = Input::new().parse(&trimmed);

                // Process the command
                // let response = process_command(input_record, &cache, &ai_client, &logger).await;
                let response = process_input(&input_record, &cache, &ai_client, &logger).await;

                // parse_response(&response.output);

                // Send response back
                let response_json = serde_json::to_string(&response).unwrap();
                // unwrap_or_else(|_| {
                //     serde_json::json!(
                //         ClientResponse {
                //             command: None,
                //             is_safe: false,
                //             output: None,
                //             error: Some("Failed to serialize response".to_string()),
                //         } // {
                //           //     "success": false,
                //           //     "output": "Failed to serialize response",
                //           //     "error": "Serialization error",
                //           //     "from_cache": false
                //           // }
                //     )
                //     .to_string()
                // });

                // logger.debug("-=-=-=--=-= RESPONSE -=-=-=-=-=-");
                // logger.debug(&response_json);
                // logger.debug("-=-=-=--=-= RESPONSE -=-=-=-=-=-");

                if let Err(e) = stream.write_all(response_json.as_bytes()).await {
                    logger.error(&format!("Failed to send response: {}", e));
                } else {
                    logger.debug("Response sent successfully");
                }
            } else {
                logger.error("Failed to read from stream");
            }
        });
    }
}

/*
pub fn parse_response(agent_response: AgentResponse) -> ClientResponse {
    // Check if there's an error first
    if let Some(error_msg) = agent_response.error {
        return ClientResponse {
            command: None,
            is_safe: false,
            output: None,
            error: Some(error_msg),
        };
    }

    // Try to parse the output as JSON with the expected format
    match serde_json::from_str::<serde_json::Value>(&agent_response.output) {
        Ok(json) => {
            // Check if it has the expected fields
            if json.get("unsafe").is_some() && json.get("output").is_some() {
                let is_safe = json
                    .get("unsafe")
                    .and_then(|v| v.as_bool())
                    .map(|unsafe_flag| !unsafe_flag) // "unsafe": true means NOT safe
                    .unwrap_or(false);

                let command_output = json
                    .get("output")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());

                // If it came from cache, extract the command from the cached output
                let command = if agent_response.from_cache {
                    // Try to extract command from cached output format "[Cached] command"
                    agent_response
                        .output
                        .strip_prefix("[Cached] ")
                        .map(|s| s.to_string())
                } else {
                    command_output.clone()
                };

                ClientResponse {
                    command,
                    is_safe,
                    output: command_output,
                    error: None,
                }
            } else {
                // JSON but not in expected format — treat as plain text
                ClientResponse {
                    command: None,
                    is_safe: false,
                    output: Some(agent_response.output),
                    error: None,
                }
            }
        }
        Err(_) => {
            // Not valid JSON — treat as plain text
            ClientResponse {
                command: None,
                is_safe: false,
                output: Some(agent_response.output),
                error: None,
            }
        }
    }
}

pub async fn __process_command(
    input: &str,
    cache: &Cache,
    ai_client: &AiClient,
    logger: &Logger,
    config: &Config,
) -> AgentResponse {
    let trimmed = input.trim();

    if trimmed.is_empty() {
        logger.warn("Empty command received");
        return AgentResponse {
            success: false,
            output: "Empty command".to_string(),
            error: Some("No input provided".to_string()),
            from_cache: false,
        };
    }

    let cmd_words = ["show", "list", "find", "get", "check", "run", "execute"];

    let first_word = trimmed.split_whitespace().next().unwrap_or("");
    let is_command = cmd_words.contains(&first_word);
    let is_question = trimmed.ends_with('?');

    if (is_command && is_question) {
        return AgentResponse {
            success: false,
            output: "Invalid command".to_string(),
            error: Some("Command cannot be a question".to_string()),
            from_cache: false,
        };
    }

    logger.debug(&format!(
        "Processing: '{}' (question: {})",
        trimmed, is_question
    ));

    // Check cache first (for non-questions)
    if !is_question {
        if let Some(cached_response) = cache.get(trimmed) {
            logger.info(&format!(
                "Cache hit for: '{}' -> '{}'",
                trimmed, cached_response
            ));

            match execute_command(&cached_response, logger) {
                Ok(output) => {
                    return AgentResponse {
                        success: true,
                        output: format!("[Cached] {}", output),
                        error: None,
                        from_cache: true,
                    };
                }
                Err(e) => {
                    logger.warn(&format!("Cached command failed: {}, falling back to AI", e));
                }
            }
        } else {
            logger.debug(&format!("Cache miss for: '{}'", trimmed));
        }
    }

    // Ask AI to interpret the input
    logger.debug(&format!("Querying {} AI...", ai_client.name()));
    let prompt = if is_question {
        format!("Question: {}\n\nProvide a detailed, helpful response to this question about Linux/system administration.", trimmed)
    } else {
        format!("Command request: {}\n\nProvide ONLY the shell command(s) to accomplish this, without any explanation. Return a single command or pipe chain. Do not include markdown formatting or backticks.", trimmed)
    };

    match ai_client.query(&prompt).await {
        Ok(ai_response) => {
            let response_len = ai_response.len();

            if is_question {
                // For questions, just log the size
                logger.info(&format!(
                    "AI response received ({} bytes) from {}",
                    response_len,
                    ai_client.name()
                ));

                // Return the AI's detailed response without logging the content
                AgentResponse {
                    success: true,
                    output: ai_response,
                    error: None,
                    from_cache: false,
                }
            } else {
                // For commands, log the response and extract the command
                logger.info(&format!(
                    "AI response received ({} bytes) from {}",
                    response_len,
                    ai_client.name()
                ));
                if config.verbose {
                    logger.debug(&format!("AI response: {}", ai_response));
                }

                let command = extract_command(&ai_response, logger);

                if let Some(cmd) = &command {
                    logger.info(&format!("Caching: '{}' -> '{}'", trimmed, cmd));
                    let _ = cache.insert(trimmed, cmd);
                }

                match command {
                    Some(cmd) => {
                        logger.debug(&format!("Executing: {}", cmd));
                        match execute_command(&cmd, logger) {
                            Ok(output) => AgentResponse {
                                success: true,
                                output: format!("[AI] {}", output),
                                error: None,
                                from_cache: false,
                            },
                            Err(e) => {
                                let error_msg = format!("AI suggested: {}\nError: {}", cmd, e);
                                logger.error(&error_msg);
                                AgentResponse {
                                    success: false,
                                    output: error_msg,
                                    error: Some(e),
                                    from_cache: false,
                                }
                            }
                        }
                    }
                    None => {
                        let raw_cmd = ai_response.trim();
                        if !raw_cmd.is_empty() && !raw_cmd.contains('\n') {
                            logger.debug(&format!("Trying raw response as command: {}", raw_cmd));
                            match execute_command(raw_cmd, logger) {
                                Ok(output) => {
                                    let _ = cache.insert(trimmed, raw_cmd);
                                    AgentResponse {
                                        success: true,
                                        output: format!("[AI] {}", output),
                                        error: None,
                                        from_cache: false,
                                    }
                                }
                                Err(e) => {
                                    let error_msg =
                                        format!("AI response: {}\nError executing: {}", raw_cmd, e);
                                    logger.error(&error_msg);
                                    AgentResponse {
                                        success: false,
                                        output: error_msg,
                                        error: Some(e),
                                        from_cache: false,
                                    }
                                }
                            }
                        } else {
                            let error_msg = format!(
                                "AI couldn't generate a valid command.\nAI Response was: {}",
                                ai_response
                            );
                            logger.warn(&error_msg);
                            AgentResponse {
                                success: false,
                                output: error_msg,
                                error: Some("Invalid command generation".to_string()),
                                from_cache: false,
                            }
                        }
                    }
                }
            }
        }
        Err(e) => {
            let error_msg = format!("AI Error ({:?}): {}", config.ai_platform, e);
            logger.error(&error_msg);
            AgentResponse {
                success: false,
                output: error_msg,
                error: Some(e.to_string()),
                from_cache: false,
            }
        }
    }
}

*/