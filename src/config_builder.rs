use std::io::{self, Write};
use std::path::PathBuf;
use crate::config::{Config, AiPlatform};
use crate::crypto::Crypto;

pub struct ConfigBuilder {
    config: Config,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        ConfigBuilder {
            config: Config::default_config(),
        }
    }
    
    pub fn run_interactive(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("╔════════════════════════════════════════════════════════════╗");
        println!("║              SysAgent Configuration Wizard                ║");
        println!("╚════════════════════════════════════════════════════════════╝");
        println!();
        
        // Show system info for transparency
        println!("🔐 System Information for Encryption:");
        println!("  Hostname: {}", hostname::get()?.to_string_lossy());
        println!("  Username: {}", whoami::username());
        println!("  OS:       {}", std::env::consts::OS);
        println!("  Arch:     {}", std::env::consts::ARCH);
        if cfg!(target_os = "linux") {
            if let Ok(machine_id) = std::fs::read_to_string("/etc/machine-id") {
                println!("  Machine:  {}", machine_id.trim());
            }
        }
        println!();
        println!("⚠️  The API key will be encrypted using this system information.");
        println!("   It can only be decrypted on this exact system.");
        println!("   If any of these change (hostname, username, etc.), you will");
        println!("   need to re-configure the API key.");
        println!();
        
        // Ask for paths
        self.ask_paths()?;
        
        // Ask for AI configuration
        self.ask_ai_config()?;
        
        // Show summary
        self.show_summary()?;
        
        // Save config
        self.save_config()?;
        
        Ok(())
    }
    
    fn ask_paths(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("📁 Server Configuration");
        println!("─────────────────────────────");
        
        self.config.socket_path = self.prompt(
            "Socket path",
            &self.config.socket_path,
            "Unix socket path for communication"
        )?;
        
        self.config.log_path = self.prompt(
            "Log file path",
            &self.config.log_path,
            "Where to write logs"
        )?;
        
        self.config.db_path = self.prompt(
            "Database path",
            &self.config.db_path,
            "Where to store command cache"
        )?;
        
        let verbose_input = self.prompt_yes_no("Enable verbose logging?", false)?;
        self.config.verbose = verbose_input;
        
        println!();
        Ok(())
    }
    
    fn ask_ai_config(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        println!("🤖 AI Configuration");
        println!("─────────────────────────────");
        
        // Ask for AI platform
        let platform_input = self.prompt_with_options(
            "AI Platform",
            "groq",
            "groq, openai, claude, local",
            &["groq", "openai", "claude", "local"]
        )?;
        self.config.ai_platform = platform_input.parse()?;
        
        // Platform-specific prompts
        match self.config.ai_platform {
            AiPlatform::Local => {
                // Ask for local URL
                let default_url = self.config.ai_address.clone()
                    .unwrap_or_else(|| "http://localhost:11434/api/generate".to_string());
                let url = self.prompt(
                    "Local AI URL",
                    &default_url,
                    "The endpoint URL for your local LLM"
                )?;
                if !url.is_empty() {
                    self.config.ai_address = Some(url);
                }
            }
            _ => {
                // For cloud providers, ask for API key
                println!("\n🔑 API Key Configuration");
                println!("  Your API key will be encrypted using system information.");
                println!("  It can only be decrypted on this machine.");
                println!("  If you change hostname or username, you'll need to re-configure.");
                println!();
                
                let api_key = self.prompt_password(
                    "API Key",
                    "Enter your API key (will be encrypted)"
                )?;
                
                if !api_key.is_empty() {
                    // Test encryption first
                    print!("  Testing encryption... ");
                    io::stdout().flush()?;
                    
                    let crypto = Crypto::new()?;
                    let encrypted = crypto.encrypt(&api_key)?;
                    
                    // Test decryption
                    match crypto.decrypt(&encrypted) {
                        Ok(decrypted) if decrypted == api_key => {
                            println!("✓");
                            self.config.ai_api_key = Some(serde_json::to_string(&encrypted)?);
                        }
                        Ok(_) => {
                            println!("⚠️  Encryption test failed (decrypted data mismatch)");
                            println!("  Please try again.");
                            return self.ask_ai_config();
                        }
                        Err(e) => {
                            println!("✗");
                            println!("  Encryption test failed: {}", e);
                            println!("  Please try again.");
                            return self.ask_ai_config();
                        }
                    }
                } else {
                    println!("  ⚠️  No API key provided. This will not work for cloud platforms.");
                }
            }
        }
        
        // Ask for AI model
        let default_model = match self.config.ai_platform {
            AiPlatform::Groq => "llama-3.1-8b-instant",
            AiPlatform::OpenAI => "gpt-4",
            AiPlatform::Claude => "claude-3-sonnet-20240229",
            AiPlatform::Local => "llama2",
        };
        
        let model = self.prompt(
            "AI Model",
            default_model,
            "The model name to use"
        )?;
        if !model.is_empty() {
            self.config.ai_model = model;
        }
        
        println!();
        Ok(())
    }
    
    fn show_summary(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("📋 Configuration Summary");
        println!("─────────────────────────────");
        println!("  Socket:      {}", self.config.socket_path);
        println!("  Log:         {}", self.config.log_path);
        println!("  Database:    {}", self.config.db_path);
        println!("  Platform:    {}", self.config.ai_platform);
        println!("  Model:       {}", self.config.ai_model);
        println!("  Verbose:     {}", self.config.verbose);
        
        if let Some(address) = &self.config.ai_address {
            println!("  Address:     {}", address);
        }
        
        if self.config.ai_api_key.is_some() {
            println!("  API Key:     ✓ Configured (encrypted)");
        } else {
            println!("  API Key:     ⚠ Not configured");
        }
        
        println!();
        Ok(())
    }
    
    fn save_config(&self) -> Result<(), Box<dyn std::error::Error>> {
        println!("💾 Save Configuration");
        println!("─────────────────────────────");
        
        let default_path = "./sysagent.cfg";
        let path = self.prompt(
            "Config file path",
            default_path,
            "Where to save the configuration"
        )?;
        
        let path = PathBuf::from(path);
        
        // Create parent directory if needed
        if let Some(parent) = path.parent() {
            if !parent.exists() {
                std::fs::create_dir_all(parent)?;
            }
        }
        
        // Save config
        let content = toml::to_string_pretty(&self.config)?;
        std::fs::write(&path, content)?;
        
        println!();
        println!("✅ Configuration saved to: {}", path.display());
        println!();
        println!("Next steps:");
        println!("  1. Start the daemon: sysagent --daemon");
        println!("  2. Test: sysagent show top 5 cpu procs");
        println!();
        println!("⚠️  Note: The API key is encrypted and tied to this system.");
        println!("   If you change hostname or username, you'll need to re-configure.");
        println!();
        
        Ok(())
    }
    
    // Helper functions for interactive prompts
    fn prompt(&self, label: &str, default: &str, help: &str) -> Result<String, Box<dyn std::error::Error>> {
        print!("  {} [{}] ({}): ", label, default, help);
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();
        
        if input.is_empty() {
            Ok(default.to_string())
        } else {
            Ok(input.to_string())
        }
    }
    
    fn prompt_password(&self, label: &str, help: &str) -> Result<String, Box<dyn std::error::Error>> {
        println!("  {}: {}", label, help);
        print!("  > ");
        io::stdout().flush()?;
        
        let password = rpassword::read_password()?;
        Ok(password.trim().to_string())
    }
    
    fn prompt_yes_no(&self, label: &str, default: bool) -> Result<bool, Box<dyn std::error::Error>> {
        let default_str = if default { "Y/n" } else { "y/N" };
        print!("  {} [{}]: ", label, default_str);
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim().to_lowercase();
        
        if input.is_empty() {
            Ok(default)
        } else {
            Ok(input == "y" || input == "yes")
        }
    }
    
    fn prompt_with_options(&self, label: &str, default: &str, options: &str, valid_options: &[&str]) -> Result<String, Box<dyn std::error::Error>> {
        println!("  {} [{}] ({}):", label, default, options);
        print!("  > ");
        io::stdout().flush()?;
        
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim().to_lowercase();
        
        if input.is_empty() {
            Ok(default.to_string())
        } else if valid_options.contains(&input.as_str()) {
            Ok(input)
        } else {
            println!("  Invalid option. Using default: {}", default);
            Ok(default.to_string())
        }
    }
}