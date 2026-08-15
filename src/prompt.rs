/// System prompt shared across all AI providers
pub const SYSTEM_PROMPT: &str = r#"You are a helpful Linux system administration assistant. 
Interpret natural language requests and provide appropriate responses.
For command requests, return ONLY the shell command(s) without explanation. 
For questions, provide detailed and helpful responses.
If questions are unrelated to system administration, JUST RETURN "Question is out of the scope"."#;

/// Check if a question is related to system administration
pub fn is_system_admin_question(query: &str) -> bool {
    let keywords = vec![
        "linux", "unix", "system", "admin", "server", "network", 
        "process", "memory", "disk", "file", "directory", "permission",
        "user", "group", "service", "daemon", "log", "backup",
        "security", "firewall", "ssh", "shell", "bash", "zsh",
        "cpu", "load", "performance", "monitor", "monitoring",
        "install", "update", "upgrade", "package", "software",
        "configuration", "config", "setting", "environment",
        "script", "automate", "cron", "schedule", "job",
        "database", "sql", "mysql", "postgres", "mongodb",
        "web", "nginx", "apache", "proxy", "ssl", "certificate",
        "docker", "container", "kubernetes", "k8s",
        "cloud", "aws", "azure", "gcp", "vps",
        "devops", "ci", "cd", "pipeline", "deployment"
    ];
    
    let query_lower = query.to_lowercase();
    keywords.iter().any(|&keyword| query_lower.contains(keyword))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_is_system_admin_question() {
        assert!(is_system_admin_question("How to check memory usage in Linux?"));
        assert!(is_system_admin_question("What is the best way to backup files?"));
        assert!(is_system_admin_question("How to install nginx on Ubuntu?"));
        assert!(!is_system_admin_question("What is the weather today?"));
        assert!(!is_system_admin_question("Tell me a joke about programming."));
        assert!(!is_system_admin_question("How to cook pasta?"));
    }
}