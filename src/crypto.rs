use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};

#[derive(Debug, Serialize, Deserialize)]
pub struct EncryptedData {
    pub ciphertext: String,
    pub nonce: String,
    pub salt: String,
}

pub struct Crypto {
    key: [u8; 32],
}

impl Crypto {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let key = Self::derive_key()?;
        Ok(Crypto { key })
    }
    
    fn derive_key() -> Result<[u8; 32], Box<dyn std::error::Error>> {
        // Collect system information
        let hostname = hostname::get()
            .map(|h| h.to_string_lossy().to_string())
            .unwrap_or_else(|_| "unknown".to_string());
        
        let username = whoami::username();
        let os = std::env::consts::OS;
        let arch = std::env::consts::ARCH;
        
        // Get machine ID (Linux)
        let machine_id = if cfg!(target_os = "linux") {
            std::fs::read_to_string("/etc/machine-id")
                .unwrap_or_else(|_| "unknown".to_string())
                .trim()
                .to_string()
        } else {
            "unknown".to_string()
        };
        
        // Combine all system info
        let system_info = format!("{}:{}:{}:{}:{}", hostname, username, os, arch, machine_id);
        
        // Use SHA256 to derive a consistent key
        let mut hasher = Sha256::new();
        hasher.update(system_info.as_bytes());
        let result = hasher.finalize();
        
        let mut key = [0u8; 32];
        key.copy_from_slice(&result);
        
        Ok(key)
    }
    
    pub fn encrypt(&self, plaintext: &str) -> Result<EncryptedData, Box<dyn std::error::Error>> {
        // Generate random nonce
        let mut nonce_bytes = [0u8; 12];
        RngCore::fill_bytes(&mut OsRng, &mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        // Generate random salt (for additional security, though not used in encryption)
        let mut salt = [0u8; 16];
        RngCore::fill_bytes(&mut OsRng, &mut salt);
        let salt_str = BASE64.encode(&salt);
        
        // Encrypt
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| format!("Failed to create cipher: {}", e))?;
        
        let ciphertext = cipher.encrypt(nonce, plaintext.as_bytes())
            .map_err(|e| format!("Encryption failed: {}", e))?;
        
        Ok(EncryptedData {
            ciphertext: BASE64.encode(&ciphertext),
            nonce: BASE64.encode(nonce_bytes),
            salt: salt_str,
        })
    }
    
    pub fn decrypt(&self, encrypted: &EncryptedData) -> Result<String, Box<dyn std::error::Error>> {
        let ciphertext = BASE64.decode(&encrypted.ciphertext)?;
        let nonce_bytes = BASE64.decode(&encrypted.nonce)?;
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        let cipher = Aes256Gcm::new_from_slice(&self.key)
            .map_err(|e| format!("Failed to create cipher: {}", e))?;
        
        let plaintext = cipher.decrypt(nonce, ciphertext.as_ref())
            .map_err(|e| format!("Decryption failed: {}", e))?;
        
        Ok(String::from_utf8(plaintext)?)
    }
}

// Helper to create a config with encrypted API key
pub fn create_encrypted_config(
    config: &mut crate::config::Config,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(api_key) = &config.ai_api_key {
        let crypto = Crypto::new()?;
        let encrypted = crypto.encrypt(api_key)?;
        
        // Replace plaintext API key with encrypted
        config.ai_api_key = Some(serde_json::to_string(&encrypted)?);
    }
    Ok(())
}

pub fn decrypt_api_key(encrypted_str: &str) -> Result<String, Box<dyn std::error::Error>> {
    let encrypted: EncryptedData = serde_json::from_str(encrypted_str)?;
    let crypto = Crypto::new()?;
    crypto.decrypt(&encrypted)
}

// Use rand's OsRng
struct OsRng;

impl RngCore for OsRng {
    fn next_u32(&mut self) -> u32 {
        let mut bytes = [0u8; 4];
        self.fill_bytes(&mut bytes);
        u32::from_le_bytes(bytes)
    }
    
    fn next_u64(&mut self) -> u64 {
        let mut bytes = [0u8; 8];
        self.fill_bytes(&mut bytes);
        u64::from_le_bytes(bytes)
    }
    
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        // use rand::RngCore;
        rand::thread_rng().fill_bytes(dest);
    }
    
    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> Result<(), rand::Error> {
        // use rand::RngCore;
        rand::thread_rng().try_fill_bytes(dest)
    }
}