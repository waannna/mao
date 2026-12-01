//! Ollama local provider

use crate::ai::{AiProvider, ChatRequest, ChatResponse, ChatChunk, ModelInfo, ModelCapabilities, HealthStatus};
use crate::utils::{Result, Error};
use async_trait::async_trait;
use reqwest::{Client, header::{HeaderMap, HeaderValue, CONTENT_TYPE}};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::time::{Duration, Instant};

pub struct OllamaProvider {
    client: Client,
    base_url: String,
    default_model: String,
}

impl OllamaProvider {
    pub fn new(base_url: String, default_model: String) -> Self {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        let client = Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(300))
            .build()
            .unwrap();

        Self {
            client,
            base_url: base_url.trim_end_matches('/').to_string(),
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
impl AiProvider for OllamaProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let url = format!("{}/api/chat", self.base_url);
        let model = self.get_model(&request);

        let mut body = serde_json::to_value(&request)?;
        body["model"] = Value::String(model);
        body["stream"] = Value::Bool(false);

        let response = self.client.post(&url).json(&body).send().await?;
        let status = response.status();
        let text = response.text().await?;

        if !status.is_success() {
            return Err(Error::Config(format!("Ollama error: {} - {}", status, text)));
        }

        #[derive(Deserialize)]
        struct OllamaResponse {
            model: String,
            created_at: String,
            message: OllamaMessage,
            done: bool,
            total_duration: Option<u64>,
            load_duration: Option<u64>,
            prompt_eval_count: Option<u32>,
            eval_count: Option<u32>,
        }
        #[derive(Deserialize)]
        struct OllamaMessage {
            role: String,
            content: String,
        }

        let ollama_resp: OllamaResponse = serde_json::from_str(&text)?;
        let prompt_tokens = ollama_resp.prompt_eval_count.unwrap_or(0);
        let completion_tokens = ollama_resp.eval_count.unwrap_or(0);

        Ok(ChatResponse {
            id: uuid::Uuid::new_v4().to_string(),
            object: "chat.completion".to_string(),
            created: chrono::Utc::now().timestamp() as u64,
            model: ollama_resp.model,
            choices: vec![crate::ai::Choice {
                index: 0,
                message: crate::ai::Message {
                    role: ollama_resp.message.role,
                    content: ollama_resp.message.content,
                    reasoning: None,
                    tool_calls: None,
                },
                finish_reason: Some("stop".to_string()),
            }],
            usage: Some(crate::ai::Usage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens + completion_tokens,
            }),
        })
    }

    async fn chat_stream(&self, request: ChatRequest) -> Result<tokio::sync::mpsc::Receiver<Result<ChatChunk>>> {
        let (tx, rx) = tokio::sync::mpsc::channel(100);
        let url = format!("{}/api/chat", self.base_url);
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
                let _ = tx.send(Err(Error::Config(format!("Ollama error: {} - {}", status, text)))).await;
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

                            if !line.is_empty() {
                                #[derive(Deserialize)]
                                struct OllamaChunk {
                                    model: String,
                                    created_at: String,
                                    message: OllamaMessage,
                                    done: bool,
                                }
                                #[derive(Deserialize)]
                                struct OllamaMessage {
                                    role: String,
                                    content: String,
                                }

                                if let Ok(ollama_chunk) = serde_json::from_str::<OllamaChunk>(&line) {
                                    let chunk = ChatChunk {
                                        id: uuid::Uuid::new_v4().to_string(),
                                        object: "chat.completion.chunk".to_string(),
                                        created: chrono::Utc::now().timestamp() as u64,
                                        model: ollama_chunk.model,
                                        choices: vec![crate::ai::ChunkChoice {
                                            index: 0,
                                            delta: crate::ai::Delta {
                                                role: Some(ollama_chunk.message.role),
                                                content: Some(ollama_chunk.message.content),
                                                reasoning: None,
                                                tool_calls: None,
                                            },
                                            finish_reason: if ollama_chunk.done { Some("stop".to_string()) } else { None },
                                        }],
                                    };
                                    if tx.send(Ok(chunk)).await.is_err() {
                                        return;
                                    }
                                    if ollama_chunk.done {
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
        let url = format!("{}/api/tags", self.base_url);
        let response = self.client.get(&url).send().await?;
        let text = response.text().await?;

        #[derive(Deserialize)]
        struct TagsResponse {
            models: Vec<OllamaModel>,
        }
        #[derive(Deserialize)]
        struct OllamaModel {
            name: String,
            size: u64,
            digest: String,
            details: Option<OllamaDetails>,
        }
        #[derive(Deserialize)]
        struct OllamaDetails {
            format: String,
            family: String,
            families: Option<Vec<String>>,
            parameter_size: String,
            quantization_level: String,
        }

        let tags: TagsResponse = serde_json::from_str(&text)?;
        Ok(tags.models.into_iter().map(|m| ModelInfo {
            id: m.name.clone(),
            name: m.name,
            provider: "ollama".to_string(),
            capabilities: ModelCapabilities {
                vision: m.details.as_ref().map(|d| d.family.contains("llava") || d.family.contains("vision")).unwrap_or(false),
                tools: true,
                reasoning: false,
                context_window: 8192,
            },
        }).collect())
    }

    async fn health_check(&self) -> Result<HealthStatus> {
        let start = Instant::now();
        let url = format!("{}/api/tags", self.base_url);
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

    fn provider_id(&self) -> &str { "ollama" }
    fn provider_name(&self) -> &str { "Ollama (Local)" }
}