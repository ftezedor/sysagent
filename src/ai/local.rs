use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use crate::config::{Config, AiPlatform};
use crate::prompt::SYSTEM_PROMPT;
use super::AiProvider;

#[derive(Debug, Serialize)]
struct LocalRequest {
    model: String,
    prompt: String,
    stream: bool,
    temperature: f32,
    max_tokens: u32,
}

#[derive(Debug, Deserialize)]
struct LocalResponse {
    response: String,
}

pub struct LocalProvider {
    client: Client,
    config: Config,
}

impl LocalProvider {
    pub fn new(config: &Config) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(LocalProvider {
            client: Client::new(),
            config: config.clone(),
        })
    }
}

#[async_trait]
impl AiProvider for LocalProvider {
    fn name(&self) -> &str {
        "Local"
    }
    
    fn model_name(&self) -> &str {
        &self.config.ai_model
    }
    
    fn platform_type(&self) -> AiPlatform {
        AiPlatform::Local
    }
    
    async fn query(&self, prompt: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync>> {
        let full_prompt = format!("{}\n\n{}", SYSTEM_PROMPT, prompt);
        
        let request = LocalRequest {
            model: self.config.ai_model.clone(),
            prompt: full_prompt,
            stream: false,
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
            return Err(format!("Local AI error: {}", error_text).into());
        }
        
        let response_data: LocalResponse = response.json().await?;
        Ok(response_data.response)
    }
}