//! OpenAI-compatible API provider

use crate::ai::{AiProvider, ChatRequest, ChatResponse, ChatChunk, ModelInfo, ModelCapabilities, HealthStatus};
use crate::utils::{Result, Error};
use async_trait::async_trait;
use reqwest::{Client, header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, Instant};

pub struct OpenAiProvider {
    client: Client,
    base_url: String,
    api_key: String,
    default_model: String,
}

impl OpenAiProvider {
    pub fn new(base_url: String, api_key: String, default_model: String) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert(AUTHORIZATION, HeaderValue::from_str(&format!("Bearer {}", api_key)).unwrap());

        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(120))
            .build()
            .unwrap();

        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key,
            default_model,
        }
    }

    fn get_model(&self, request: &ChatRequest) -> String {
        if request.model.is_empty() {
            self.default_model.clone()
        } else {
            request.model.clone()
        }
    }
}

#[async_trait]
impl AiProvider for OpenAiProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let url = format!("{}/v1/chat/completions", self.base_url);
        let model = self.get_model(&request);

        let mut body = serde_json::to_value(&request)?;
        body["model"] = Value::String(model);
        body["stream"] = Value::Bool(false);

        let response = self.client.post(&url).json(&body).send().await?;
        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(Error::Config(format!("API error: {} - {}", status, text)));
        }

        let chat_response: ChatResponse = serde_json::from_str(&text)?;
        Ok(chat_response)
    }

    async fn chat_stream(&self, request: ChatRequest) -> Result<tokio::sync::mpsc::Receiver<Result<ChatChunk>>> {
        let (tx, rx) = tokio::sync::mpsc::channel(100);
        let url = format!("{}/v1/chat/completions", self.base_url);
        let model = self.get_model(&request);
        let client = self.client.clone();

        let mut body = serde_json::to_value(&request)?;
        body["model"] = Value::String(model);
        body["stream"] = Value::Bool(true);

        tokio::spawn(async move {
            let response = match client.post(&url).json(&body).send().await {
                Ok(r) => r,
                Err(e) => {
                    let _ = tx.send(Err(Error::Http(e))).await;
                    return;
                }
            };

            if !response.status().is_success() {
                let status = response.status();
                let text = response.text().await.unwrap_or_default();
                let _ = tx.send(Err(Error::Config(format!("API error: {} - {}", status, text)))).await;
                return;
            }

            let mut stream = response.bytes_stream();
            let mut buffer = String::new();

            use futures_util::StreamExt;
            while let Some(chunk_result) = stream.next().await {
                match chunk_result {
                    Ok(chunk) => {
                        buffer.push_str(&String::from_utf8_lossy(&chunk));
                        while let Some(line_end) = buffer.find('\n') {
                            let line = buffer[..line_end].trim().to_string();
                            buffer = buffer[line_end + 1..].to_string();

                            if line.starts_with("data: ") {
                                let data = &line[6..];
                                if data == "[DONE]" {
                                    return;
                                }
                                if let Ok(chunk) = serde_json::from_str::<ChatChunk>(data) {
                                    if tx.send(Ok(chunk)).await.is_err() {
                                        return;
                                    }
                                }
                            }
                        }
                    }
                    Err(e) => {
                        let _ = tx.send(Err(Error::Http(e))).await;
                        return;
                    }
                }
            }
        });

        Ok(rx)
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let url = format!("{}/v1/models", self.base_url);
        let response = self.client.get(&url).send().await?;
        let text = response.text().await?;

        #[derive(Deserialize)]
        struct ModelsResponse {
            data: Vec<ModelData>,
        }
        #[derive(Deserialize)]
        struct ModelData {
            id: String,
            owned_by: String,
        }

        let models: ModelsResponse = serde_json::from_str(&text)?;
        Ok(models.data.into_iter().map(|m| {
            let id = m.id.clone();
            ModelInfo {
                id: id.clone(),
                name: m.id,
                provider: "openai".to_string(),
                capabilities: ModelCapabilities {
                    vision: id.contains("vision") || id.contains("gpt-4"),
                    tools: true,
                    reasoning: id.contains("o1") || id.contains("o3"),
                    context_window: 128000,
                },
            }
        }).collect())
    }

    async fn health_check(&self) -> Result<HealthStatus> {
        let start = Instant::now();
        let url = format!("{}/v1/models", self.base_url);
        match self.client.get(&url).send().await {
            Ok(response) => {
                let latency = start.elapsed().as_millis() as u64;
                Ok(HealthStatus {
                    healthy: response.status().is_success(),
                    latency_ms: Some(latency),
                    error: if response.status().is_success() { None } else { Some(response.status().to_string()) },
                })
            }
            Err(e) => Ok(HealthStatus {
                healthy: false,
                latency_ms: None,
                error: Some(e.to_string()),
            }),
        }
    }

    fn provider_id(&self) -> &str { "openai" }
    fn provider_name(&self) -> &str { "OpenAI-compatible API" }
}