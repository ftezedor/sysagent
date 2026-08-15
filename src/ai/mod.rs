use async_trait::async_trait;
use crate::config::{Config, AiPlatform};

mod groq;
mod openai;
mod claude;
mod local;

pub use groq::GroqProvider;
pub use openai::OpenAIProvider;
pub use claude::ClaudeProvider;
pub use local::LocalProvider;

// Trait that all AI providers must implement
#[async_trait]
pub trait AiProvider: Send + Sync {
    fn name(&self) -> &str;
    fn model_name(&self) -> &str;
    fn platform_type(&self) -> AiPlatform;
    async fn query(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>>;
}

// Factory to create the appropriate provider
pub struct AiClient {
    provider: Box<dyn AiProvider>,
}

impl AiClient {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        let provider: Box<dyn AiProvider> = match config.ai_platform {
            AiPlatform::Groq => Box::new(GroqProvider::new(config)?),
            AiPlatform::OpenAI => Box::new(OpenAIProvider::new(config)?),
            AiPlatform::Claude => Box::new(ClaudeProvider::new(config)?),
            AiPlatform::Local => Box::new(LocalProvider::new(config)?),
        };
        
        Ok(AiClient { provider })
    }
    
    pub fn name(&self) -> &str {
        self.provider.name()
    }
    
    pub fn model_name(&self) -> &str {
        self.provider.model_name()
    }
    

    pub fn platform_type(&self) -> AiPlatform {
        self.provider.platform_type()
    }
    
    pub async fn query(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        self.provider.query(prompt).await
    }
}