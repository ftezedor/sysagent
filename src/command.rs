use regex::Regex;

use crate::logger::Logger;

/// Extracts a shell command from an AI response.
///
/// The returned command is a complete shell command line and may contain
/// pipes, redirects, substitutions, and other shell syntax.
pub fn extract_command(ai_response: &str, logger: &Logger) -> Option<String> {
    // First, try to extract a command from a fenced code block.
    let code_block_re =
        Regex::new(r"(?s)```(?:bash|sh|shell)?\s*\n(.*?)\n```").unwrap();

    if let Some(captures) = code_block_re.captures(ai_response) {
        if let Some(command) = captures.get(1) {
            let command = command.as_str().trim();

            if !command.is_empty() && command.len() < 500 {
                logger.debug(&format!(
                    "Extracted command from code block: {}",
                    command
                ));

                return Some(command.to_string());
            }
        }
    }

    // Commands commonly returned by the AI.
    let command_re = Regex::new(
        r"(?m)^\s*(ls|cd|pwd|echo|cat|grep|awk|sed|find|ps|top|htop|df|du|free|uname|whoami|id|date|uptime|wget|curl|ping|ssh|scp|rsync|tar|gzip|gunzip|zip|unzip|chmod|chown|mkdir|rm|cp|mv|touch|head|tail|less|more|sort|uniq|wc|tr|cut|paste|join|comm|diff|patch|make|gcc|g\+\+|python|perl|ruby|node|npm|pip|apt|yum|dnf|pacman|systemctl|service|journalctl|dmesg|ifconfig|ip|netstat|ss|route|nmap|telnet|nc|tcpdump|iptables|firewall-cmd|ufw|lsof|kill|killall|pgrep|pkill|renice|nice|time|watch|screen|tmux|nohup|bg|fg|jobs|wait|sleep|xargs|parallel)\b.*$",
    )
    .unwrap();

    if let Some(capture) = command_re.find(ai_response) {
        let command = capture.as_str().trim();

        if !command.is_empty() && command.len() < 500 {
            logger.debug(&format!(
                "Extracted command from response: {}",
                command
            ));

            return Some(command.to_string());
        }
    }

    // If the entire response is a single line, it may itself be a command.
    let lines: Vec<&str> = ai_response.lines().collect();

    if lines.len() == 1 {
        let line = lines[0].trim();

        if !line.is_empty() && line.len() < 500 {
            let single_command_re = Regex::new(
                r"^(ls|cd|pwd|echo|cat|grep|awk|sed|find|ps|top|htop|df|du|free|uname|whoami|id|date|uptime|wget|curl|ping|ssh|scp|rsync|tar|gzip|gunzip|zip|unzip|chmod|chown|mkdir|rm|cp|mv|touch|head|tail|less|more|sort|uniq|wc|tr|cut|paste|join|comm|diff|patch|make|gcc|g\+\+|python|perl|ruby|node|npm|pip|apt|yum|dnf|pacman|systemctl|service|journalctl|dmesg|ifconfig|ip|netstat|ss|route|nmap|telnet|nc|tcpdump|iptables|firewall-cmd|ufw|lsof|kill|killall|pgrep|pkill|renice|nice|time|watch|screen|tmux|nohup|bg|fg|jobs|wait|sleep|xargs|parallel)\b.*$",
            )
            .unwrap();

            if single_command_re.is_match(line) {
                logger.debug(&format!(
                    "Extracted command from single-line response: {}",
                    line
                ));

                return Some(line.to_string());
            }
        }
    }

    // Special case: "top 5" requests.
    let response_lower = ai_response.to_lowercase();

    if response_lower.contains("top 5")
        || response_lower.contains("top five")
    {
        let command = "ps aux --sort=-%cpu | head -6";

        logger.debug(&format!(
            "Using default command for 'top 5': {}",
            command
        ));

        return Some(command.to_string());
    }

    logger.warn("Could not extract any command from AI response");

    None
}

/// Executes a complete shell command locally.
///
/// The command is intentionally executed through bash because `command`
/// represents a complete shell command and may contain pipes, redirects,
/// command substitution, globbing, `&&`, `||`, etc.
///
/// Safety/authorization is deliberately NOT handled here. The caller must
/// check AgentResponse::safe before invoking this function.
pub fn execute_command(command: &str, logger: &Logger) -> Result<String, String> {
    let command = command.trim();

    if command.is_empty() {
        return Err("Empty command".to_string());
    }

    if command.len() > 500 {
        return Err("Command exceeds maximum allowed length".to_string());
    }

    logger.debug(&format!("Executing command: {}", command));

    let output = std::process::Command::new("bash")
        .arg("-c")
        .arg(command)
        .output()
        .map_err(|error| {
            let message = format!("Failed to execute command: {}", error);
            logger.error(&message);
            message
        })?;

    let stdout = String::from_utf8_lossy(&output.stdout)
        .trim_end()
        .to_string();

    let stderr = String::from_utf8_lossy(&output.stderr)
        .trim_end()
        .to_string();

    let exit_code = output.status.code().unwrap_or(-1);

    logger.debug(&format!(
        "Command exited with status: {}",
        exit_code
    ));

    if output.status.success() {
        if !stderr.is_empty() {
            logger.debug(&format!("Command stderr: {}", stderr));
        }

        if stdout.is_empty() {
            Ok(stderr)
        } else if stderr.is_empty() {
            Ok(stdout)
        } else {
            Ok(format!("{}\n{}", stdout, stderr))
        }
    } else {
        let error = if stderr.is_empty() {
            format!("Command exited with status {}", exit_code)
        } else {
            stderr
        };

        logger.error(&format!(
            "Command failed with exit code {}: {}",
            exit_code, error
        ));

        Err(error)
    }
}