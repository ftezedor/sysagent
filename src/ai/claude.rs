use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::config::{Config, AiPlatform};
use crate::prompt::SYSTEM_PROMPT;
use super::AiProvider;

#[derive(Debug, Serialize)]
struct ClaudeMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct ClaudeRequest {
    model: String,
    messages: Vec<ClaudeMessage>,
    max_tokens: u32,
    temperature: f32,
    system: String,
}

#[derive(Debug, Deserialize)]
struct ClaudeResponse {
    content: Vec<ClaudeContent>,
}

#[derive(Debug, Deserialize)]
struct ClaudeContent {
    text: String,
}

pub struct ClaudeProvider {
    client: Client,
    config: Config,
}

impl ClaudeProvider {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(ClaudeProvider {
            client: Client::new(),
            config: config.clone(),
        })
    }
}

#[async_trait]
impl AiProvider for ClaudeProvider {
    fn name(&self) -> &str {
        "Claude"
    }
    
    fn model_name(&self) -> &str {
        &self.config.ai_model
    }
    
    fn platform_type(&self) -> AiPlatform {
        AiPlatform::Claude
    }
    
    async fn query(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let request = ClaudeRequest {
            model: self.config.ai_model.clone(),
            messages: vec![
                ClaudeMessage {
                    role: "user".to_string(),
                    content: prompt.to_string(),
                }
            ],
            max_tokens: 500,
            temperature: 0.3,
            system: SYSTEM_PROMPT.to_string(),
        };
        
        let url = self.config.get_api_url();
        let headers = self.config.get_headers();
        
        let mut request_builder = self.client.post(&url);
        for (key, value) in headers {
            request_builder = request_builder.header(&key, &value);
        }
        
        let response = request_builder
            .json(&request)
            .send()
            .await?;
        
        if !response.status().is_success() {
            let error_text = response.text().await?;
            return Err(format!("Claude API error: {}", error_text).into());
        }
        
        let response_data: ClaudeResponse = response.json().await?;
        
        if let Some(content) = response_data.content.first() {
            Ok(content.text.clone())
        } else {
            Err("No response from Claude API".into())
        }
    }
}