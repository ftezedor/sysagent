use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::config::{Config, AiPlatform};
use crate::prompt::SYSTEM_PROMPT;
use super::AiProvider;

#[derive(Debug, Serialize, Deserialize)]
struct OpenAIMessage {
    role: String,
    content: String,
}

#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: OpenAIMessage,
}

pub struct OpenAIProvider {
    client: Client,
    config: Config,
}

impl OpenAIProvider {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(OpenAIProvider {
            client: Client::new(),
            config: config.clone(),
        })
    }
}

#[async_trait]
impl AiProvider for OpenAIProvider {
    fn name(&self) -> &str {
        "OpenAI"
    }
    
    fn model_name(&self) -> &str {
        &self.config.ai_model
    }
    
    fn platform_type(&self) -> AiPlatform {
        AiPlatform::OpenAI
    }
    
    async fn query(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let messages = vec![
            OpenAIMessage {
                role: "system".to_string(),
                content: SYSTEM_PROMPT.to_string(),
            },
            OpenAIMessage {
                role: "user".to_string(),
                content: prompt.to_string(),
            },
        ];
        
        let request = OpenAIRequest {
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
            return Err(format!("OpenAI API error: {}", error_text).into());
        }
        
        let response_data: OpenAIResponse = response.json().await?;
        
        if let Some(choice) = response_data.choices.first() {
            Ok(choice.message.content.clone())
        } else {
            Err("No response from OpenAI API".into())
        }
    }
}