use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::ai::AiClient;
use crate::cache::Cache;
use crate::logger::Logger;
use crate::os::OS;

use std::sync::Arc;

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum InputSafety {
    Safe,
    Unsafe,
    Unknown,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Serialize)]
pub enum InputType {
    Command,
    Question,
    Unknown,
}

pub struct InputRecord {
    pub input: String,
    pub input_type: InputType,
    pub input_safety: Option<InputSafety>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ClientResponse {
    pub command: Option<String>,
    pub is_safe: bool,
    pub output: Option<String>,
    pub error: Option<String>,
}

pub struct Input {
    commands: HashMap<String, InputSafety>,
}

impl Input {
    pub fn new() -> Self {
        let mut commands = HashMap::new();

        // Safe commands
        let safe = include_str!("../files/safe_words.txt");
        for line in safe.lines().map(|s| s.trim().to_lowercase()) {
            if !line.is_empty() {
                commands.insert(line, InputSafety::Safe);
            }
        }

        // Unsafe commands
        let unsafe_list = include_str!("../files/unsafe_words.txt");
        for line in unsafe_list.lines().map(|s| s.trim().to_lowercase()) {
            if !line.is_empty() {
                commands.insert(line, InputSafety::Unsafe);
            }
        }

        Input { commands }
    }

    pub fn parse(&self, input: &str) -> InputRecord {
        let input_trimmed = input.trim();
        let first_word = self.get_first_word(input_trimmed).unwrap_or("");

        let input_type = {
            if self.contains(first_word) {
                InputType::Command
            } else if input_trimmed.ends_with('?') {
                InputType::Question
            } else {
                InputType::Unknown
            }
        };

        let input_safety = {
            if input_type == InputType::Command {
                self.get_safety(first_word)
            } else {
                Some(InputSafety::Unknown)
            }
        };

        InputRecord {
            input: input_trimmed.to_string(),
            input_type,
            input_safety,
        }
    }

    /// Returns the safety level of a command, or None if invalid
    fn get_safety(&self, word: &str) -> Option<InputSafety> {
        self.commands.get(word).copied()
    }

    /// Returns true if the word is in the list
    pub fn contains(&self, word: &str) -> bool {
        self.commands.contains_key(word)
    }

    fn get_first_word<'a>(&'a self, input: &'a str) -> Option<&'a str> {
        input.trim().split_whitespace().next()
    }
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct AgentResponse {
    pub command: Option<String>,
    pub safe: bool,
    pub cached: bool,
    pub output: Option<String>,
    pub error: Option<String>,
}

pub async fn process_input(
    input_record: &InputRecord,
    cache: &Arc<Cache>,
    ai_client: &Arc<AiClient>,
    logger: &Logger,
) -> AgentResponse {
    if input_record.input_type == InputType::Unknown {
        return AgentResponse {
            command: None,
            safe: false,
            output: None,
            error: Some("Cannot fulfill your request".to_string()),
            cached: false,
        };
    }

    if input_record.input_type == InputType::Command {
        if let Some(cached_response) = get_from_cache(input_record.input.as_str(), cache, logger) {
            return cached_response;
        }
    }

    logger.debug(&format!(
        "Processing {:?}: '{:?}'",
        input_record.input_type, input_record.input
    ));

    let response: AgentResponse = get_from_ai(input_record, ai_client, logger).await;

    // if command, update cache
    if input_record.input_type == InputType::Command && response.error.is_none() {
        upsert_cache(
            input_record.input.as_str(),
            response.command.as_ref().unwrap(),
            input_record.input_safety == Some(InputSafety::Unsafe),
            cache,
        );
    }

    return response;
}

async fn get_from_ai(input_record: &InputRecord, ai_client: &Arc<AiClient>, logger: &Logger) -> AgentResponse {

    let prompt = match input_record.input_type {
        InputType::Command => get_command_prompt(input_record.input.as_str()),
        InputType::Question => get_question_prompt(input_record.input.as_str()),
        InputType::Unknown => "Cannot fulfill your request".to_string(),
    };

    match ai_client.query(&prompt).await {
        Ok(r) => {
            let len = r.len();
            logger.info(&format!(
                "AI response received ({} bytes) from {}",
                len,
                ai_client.name()
            ));

            let raw = parse_raw_output(r.as_str());

            let is_command = input_record.input_type == InputType::Command;

            AgentResponse {
                command: is_command.then(|| raw.output.clone()),
                cached: false,
                safe: !raw.is_unsafe,
                output: (!is_command).then(|| raw.output),
                error: None,
            }
            
        }
        Err(e) => {
            // let error_msg = format!("AI Error ({:?}): {}", config.ai_platform, e);
            let error_msg = format!("AI Error ({:?}): {}", "config.ai_platform", e);
            logger.error(&error_msg);
            AgentResponse {
                command: None,
                cached: false,
                safe: false,
                output: None,
                error: Some(e.to_string()),
            }
        }
    }
}

fn get_from_cache(input: &str, cache: &Arc<Cache>, logger: &Logger) -> Option<AgentResponse> {
    if let Some(r) = cache.get(input) {
        logger.debug(&format!("Cache hit for {}", input));
        // let r = parse_raw_output(r.as_str());

        return Some(AgentResponse {
            command: Some(r.command.clone()),
            cached: true,
            safe: !r.safe,
            output: None,
            error: None,
        });
    }

    None
}

fn upsert_cache(input: &str, output: &str, safe: bool, cache: &Arc<Cache>) {
    cache.upsert(input, output, !safe);
}

fn get_command_prompt(input: &str) -> String {
    let prompt = include_str!("../files/command_prompt.txt");
    format!("{}\n\n{}\n\nRequest: {}", prompt, OS.get_info(), input)
}

fn get_question_prompt(input: &str) -> String {
    let prompt = include_str!("../files/question_prompt.txt");
    format!("{}\n\n{}\n\nRequest: {}", prompt, OS.get_info(), input)
}

#[derive(Debug, Deserialize)]
struct RawAIOutput {
    #[serde(rename = "unsafe", default = "default_true")]
    is_unsafe: bool,
    output: String,
}

// Small inline function
fn default_true() -> bool {
    true
}

fn parse_raw_output(output: &str) -> RawAIOutput {
    let sanitized = sanitize_json_control_chars(output);
    // println!("Sanitized AI output: {}", sanitized);
    serde_json::from_str::<RawAIOutput>(&sanitized).unwrap()
}

fn sanitize_json_control_chars(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut in_string = false;
    let mut escaped = false;

    for c in input.chars() {
        if in_string {
            if escaped {
                out.push(c);
                escaped = false;
            } else if c == '\\' {
                out.push(c);
                escaped = true;
            } else if c == '"' {
                out.push(c);
                in_string = false;
            } else if c.is_control() {
                // escape raw control chars found inside a string literal
                match c {
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    _ => out.push_str(&format!("\\u{:04x}", c as u32)),
                }
            } else {
                out.push(c);
            }
        } else {
            if c == '"' {
                in_string = true;
            }
            out.push(c);
        }
    }

    out
}

