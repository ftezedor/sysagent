use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;
use chrono::Local;

#[derive(Clone)]
pub struct Logger {
    log_path: String,
}

impl Logger {
    pub fn new(log_path: &str) -> Self {
        // Try to create log directory if it doesn't exist
        if let Some(parent) = PathBuf::from(log_path).parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        
        Logger {
            log_path: log_path.to_string(),
        }
    }
    
    fn log(&self, level: &str, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let log_entry = format!("[{}] [{}] {}\n", timestamp, level, message);
        
        // Write to file
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.log_path)
        {
            let _ = file.write_all(log_entry.as_bytes());
            let _ = file.flush();
        }
        
        // Also print to console for errors
        if level == "ERROR" {
            eprintln!("{}", log_entry.trim());
        }
    }
    
    pub fn info(&self, message: &str) {
        self.log("INFO", message);
    }
    
    pub fn error(&self, message: &str) {
        self.log("ERROR", message);
    }
    
    pub fn warn(&self, message: &str) {
        self.log("WARN", message);
    }
    
    pub fn debug(&self, message: &str) {
        self.log("DEBUG", message);
    }
}