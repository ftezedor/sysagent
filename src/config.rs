use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::str::FromStr;
use serde::{Deserialize, Serialize};
use nix::unistd::Uid;
use crate::crypto::decrypt_api_key;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum AiPlatform {
    Groq,
    OpenAI,
    Claude,
    Local,
}

impl FromStr for AiPlatform {
    type Err = String;
    
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "groq" => Ok(AiPlatform::Groq),
            "openai" => Ok(AiPlatform::OpenAI),
            "claude" => Ok(AiPlatform::Claude),
            "local" => Ok(AiPlatform::Local),
            _ => Err(format!("Unknown AI platform: {}", s)),
        }
    }
}

impl std::fmt::Display for AiPlatform {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AiPlatform::Groq => write!(f, "groq"),
            AiPlatform::OpenAI => write!(f, "openai"),
            AiPlatform::Claude => write!(f, "claude"),
            AiPlatform::Local => write!(f, "local"),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    pub config_path: String,
    // Server settings
    pub socket_path: String,
    pub log_path: String,
    pub db_path: String,
    pub verbose: bool,
    
    // AI settings
    pub ai_platform: AiPlatform,
    pub ai_address: Option<String>,
    pub ai_model: String,
    pub ai_api_key: Option<String>, // Will be encrypted
}

impl Config {
    pub fn default_config() -> Self {
        let uid = Uid::current().as_raw();
        
        Config {
            config_path: "".to_string(),
            socket_path: format!("/run/user/{}/sysagent.sock", uid),
            log_path: "/var/log/sysagent.log".to_string(),
            db_path: format!("/run/user/{}/sysagent.db", uid),
            verbose: false,
            ai_platform: AiPlatform::Groq,
            ai_address: None,
            ai_model: "llama-3.1-8b-instant".to_string(),
            ai_api_key: None,
        }
    }
    
    pub fn load(config_path: Option<&str>) -> Result<Self, Box<dyn std::error::Error>> {
        let path = if let Some(path) = config_path {
            let p = Path::new(path);
            if !p.exists() {
                return Err(format!("Config file not found: {}", p.display()).into());
            }
            p.to_path_buf()
        } else {
            let search_paths = vec![
                PathBuf::from("sysagent.cfg"),
                Self::get_config_dir().join("sysagent.cfg"),
                PathBuf::from("/etc/sysagent.cfg"),
            ];
            
            let mut found_path = None;
            for path in search_paths {
                if path.exists() {
                    found_path = Some(path);
                    break;
                }
            }
            
            match found_path {
                Some(path) => path,
                None => {
                    return Err("Config file not found in any of the following locations:\n  - ./sysagent.cfg\n  - ~/.config/sysagent/sysagent.cfg\n  - /etc/sysagent.cfg\n\nPlease create a config file or specify one with --config".into());
                }
            }
        };
        
        // let content = fs::read_to_string(&path)?;
        
        // let config = if content.trim().starts_with('[') {
        //     Self::parse_toml(&content)?
        // } else {
        //     Self::parse_key_value(&content)?
        // };

        let config = Self::parse_config_file(&path)?;

        // Validate config
        config.validate()?;
        
        Ok(config)
    }
    
    fn get_config_dir() -> PathBuf {
        if let Ok(home) = env::var("HOME") {
            PathBuf::from(home).join(".config").join("sysagent")
        } else {
            PathBuf::from("/etc/sysagent")
        }
    }

    fn parse_config_file(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(path)?;
        
        let mut config = if content.trim().starts_with('[') {
            Self::parse_toml(&content)?
        } else {
            Self::parse_key_value(&content)?
        };
        
        config.config_path = path.display().to_string();
        Ok(config)
    }
    
    fn parse_toml(content: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let config: Config = toml::from_str(content)?;
        Ok(config)
    }
    
    fn parse_key_value(content: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut config = Self::default_config();
        
        config.config_path = "".to_string();

        for line in content.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            
            if let Some((key, value)) = line.split_once('=') {
                let key = key.trim();
                let value = value.trim().trim_matches('"').trim_matches('\'');
                
                match key {
                    "socket_path" => config.socket_path = value.to_string(),
                    "log_path" => config.log_path = value.to_string(),
                    "db_path" => config.db_path = value.to_string(),
                    "verbose" => config.verbose = value.parse().unwrap_or(false),
                    "ai_platform" => {
                        config.ai_platform = value.parse().unwrap_or(AiPlatform::Groq);
                    }
                    "ai_address" => {
                        if !value.is_empty() {
                            config.ai_address = Some(value.to_string());
                        }
                    }
                    "ai_model" => {
                        if !value.is_empty() {
                            config.ai_model = value.to_string();
                        }
                    }
                    "ai_api_key" => {
                        if !value.is_empty() {
                            config.ai_api_key = Some(value.to_string());
                        }
                    }
                    _ => {}
                }
            }
        }
        
        Ok(config)
    }
    
    fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        match self.ai_platform {
            AiPlatform::Groq => {
                if self.ai_api_key.is_none() || self.ai_api_key.as_ref().unwrap().is_empty() {
                    return Err("ai_api_key is required when using Groq platform".into());
                }
                if self.ai_model.is_empty() {
                    return Err("ai_model must be set for Groq platform (e.g., llama-3.1-8b-instant)".into());
                }
            }
            AiPlatform::OpenAI => {
                if self.ai_api_key.is_none() || self.ai_api_key.as_ref().unwrap().is_empty() {
                    return Err("ai_api_key is required when using OpenAI platform".into());
                }
                if self.ai_model.is_empty() {
                    return Err("ai_model must be set for OpenAI platform (e.g., gpt-4)".into());
                }
            }
            AiPlatform::Claude => {
                if self.ai_api_key.is_none() || self.ai_api_key.as_ref().unwrap().is_empty() {
                    return Err("ai_api_key is required when using Claude platform".into());
                }
                if self.ai_model.is_empty() {
                    return Err("ai_model must be set for Claude platform (e.g., claude-3-sonnet-20240229)".into());
                }
            }
            AiPlatform::Local => {
                if let Some(address) = &self.ai_address {
                    if !address.starts_with("http://") && !address.starts_with("https://") {
                        return Err("ai_address must start with http:// or https:// for local platform".into());
                    }
                }
                if self.ai_model.is_empty() {
                    return Err("ai_model must be set for local platform (e.g., llama2)".into());
                }
            }
        }
        Ok(())
    }
    
    pub fn get_api_key(&self) -> Result<String, Box<dyn std::error::Error>> {
        match &self.ai_api_key {
            Some(key) => {
                // Check if it's encrypted (starts with { which indicates JSON)
                if key.starts_with('{') && key.contains("ciphertext") {
                    match decrypt_api_key(key) {
                        Ok(decrypted) => Ok(decrypted),
                        Err(e) => {
                            Err(format!("Failed to decrypt API key. The key was encrypted on a different system or the system information has changed. Please re-configure with: sysagent --configure\n\nError: {}", e).into())
                        }
                    }
                } else {
                    // Plain text key (legacy or from config builder)
                    Ok(key.clone())
                }
            }
            None => Err(format!("No API key found for {} platform", self.ai_platform).into()),
        }
    }
    
    pub fn get_api_url(&self) -> String {
        match self.ai_platform {
            AiPlatform::Groq => "https://api.groq.com/openai/v1/chat/completions".to_string(),
            AiPlatform::OpenAI => "https://api.openai.com/v1/chat/completions".to_string(),
            AiPlatform::Claude => "https://api.anthropic.com/v1/messages".to_string(),
            AiPlatform::Local => {
                self.ai_address.clone()
                    .unwrap_or_else(|| "http://localhost:11434/api/generate".to_string())
            }
        }
    }
    
    pub fn get_headers(&self) -> Vec<(String, String)> {
        let mut headers = Vec::new();
        
        match self.ai_platform {
            AiPlatform::Groq | AiPlatform::OpenAI => {
                if let Ok(api_key) = self.get_api_key() {
                    headers.push(("Authorization".to_string(), format!("Bearer {}", api_key)));
                    headers.push(("Content-Type".to_string(), "application/json".to_string()));
                }
            }
            AiPlatform::Claude => {
                if let Ok(api_key) = self.get_api_key() {
                    headers.push(("x-api-key".to_string(), api_key));
                    headers.push(("anthropic-version".to_string(), "2023-06-01".to_string()));
                    headers.push(("Content-Type".to_string(), "application/json".to_string()));
                }
            }
            AiPlatform::Local => {
                headers.push(("Content-Type".to_string(), "application/json".to_string()));
            }
        }
        
        headers
    }
    
    // pub fn save_to_file(&self, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    //     let content = toml::to_string_pretty(self)?;
    //     fs::write(path, content)?;
    //     Ok(())
    // }
}