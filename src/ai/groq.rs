use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::config::{Config, AiPlatform};
use crate::prompt::SYSTEM_PROMPT;
use super::AiProvider;

#[derive(Debug, Serialize, Deserialize)]
struct GroqMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct GroqRequest {
    model: String,
    messages: Vec<GroqMessage>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct GroqResponse {
    choices: Vec<GroqChoice>,
}

#[derive(Debug, Deserialize)]
struct GroqChoice {
    message: GroqMessage,
}

pub struct GroqProvider {
    client: Client,
    config: Config,
}

impl GroqProvider {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(GroqProvider {
            client: Client::new(),
            config: config.clone(),
        })
    }
}

#[async_trait]
impl AiProvider for GroqProvider {
    fn name(&self) -> &str {
        "Groq"
    }
    
    fn model_name(&self) -> &str {
        &self.config.ai_model
    }
    
    fn platform_type(&self) -> AiPlatform {
        AiPlatform::Groq
    }
    
    async fn query(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let messages = vec![
            GroqMessage {
                role: "system".to_string(),
                content: SYSTEM_PROMPT.to_string(),
            },
            GroqMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ];
        
        let request = GroqRequest {
            model: self.config.ai_model.clone(),
            messages,
            temperature: 0.3,
            max_tokens: 500,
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
            return Err(format!("Groq API error: {}", error_text).into());
        }
        
        let response_data: GroqResponse = response.json().await?;
        
        if let Some(choice) = response_data.choices.first() {
            Ok(choice.message.content.clone())
        } else {
            Err("No response from Groq API".into())
        }
    }
}