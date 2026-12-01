//! Provider registry for managing multiple AI providers

use crate::ai::{AiProvider, ModelInfo, HealthStatus};
use crate::utils::{Result, Error};
use crate::ai::openai::OpenAiProvider;
use crate::ai::ollama::OllamaProvider;
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

pub struct ProviderRegistry {
    providers: RwLock<HashMap<String, Arc<dyn AiProvider>>>,
    default_provider: RwLock<Option<String>>,
}

impl ProviderRegistry {
    pub fn new() -> Self {
        Self {
            providers: RwLock::new(HashMap::new()),
            default_provider: RwLock::new(None),
        }
    }

    pub fn register(&self, provider: Arc<dyn AiProvider>) {
        let id = provider.provider_id().to_string();
        self.providers.write().insert(id.clone(), provider);
        if self.default_provider.read().is_none() {
            *self.default_provider.write() = Some(id);
        }
    }

    pub fn unregister(&self, provider_id: &str) {
        self.providers.write().remove(provider_id);
        if self.default_provider.read().as_deref() == Some(provider_id) {
            *self.default_provider.write() = self.providers.read().keys().next().cloned();
        }
    }

    pub fn get(&self, provider_id: &str) -> Option<Arc<dyn AiProvider>> {
        self.providers.read().get(provider_id).cloned()
    }

    pub fn get_default(&self) -> Option<Arc<dyn AiProvider>> {
        self.default_provider.read().as_deref().and_then(|id| self.get(id))
    }

    pub fn set_default(&self, provider_id: &str) -> Result<()> {
        if self.providers.read().contains_key(provider_id) {
            *self.default_provider.write() = Some(provider_id.to_string());
            Ok(())
        } else {
            Err(Error::NotFound(format!("Provider not found: {}", provider_id)))
        }
    }

    pub fn list_providers(&self) -> Vec<String> {
        self.providers.read().keys().cloned().collect()
    }

    pub async fn list_all_models(&self) -> Result<Vec<ModelInfo>> {
        let mut all_models = Vec::new();
        for provider in self.providers.read().values() {
            match provider.list_models().await {
                Ok(models) => all_models.extend(models),
                Err(e) => eprintln!("Failed to list models from {}: {}", provider.provider_id(), e),
            }
        }
        Ok(all_models)
    }

    pub async fn health_check_all(&self) -> HashMap<String, HealthStatus> {
        let mut results = HashMap::new();
        for (id, provider) in self.providers.read().iter() {
            match provider.health_check().await {
                Ok(status) => { results.insert(id.clone(), status); }
                Err(e) => { results.insert(id.clone(), HealthStatus {
                    healthy: false,
                    latency_ms: None,
                    error: Some(e.to_string()),
                }); }
            }
        }
        results
    }

    pub fn create_openai(base_url: String, api_key: String, default_model: String) -> Arc<dyn AiProvider> {
        Arc::new(OpenAiProvider::new(base_url, api_key, default_model))
    }

    pub fn create_ollama(base_url: String, default_model: String) -> Arc<dyn AiProvider> {
        Arc::new(OllamaProvider::new(base_url, default_model))
    }
}

impl Default for ProviderRegistry {
    fn default() -> Self {
        Self::new()
    }
}