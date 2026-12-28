use std::collections::HashMap;

use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ArtifactHubRegistryProviderResponse {
    pub version: String,
}

pub struct ArtifactHubRegistryClient {
    client: Client,
}

impl ArtifactHubRegistryClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn do_requests(
        &self,
        sources: Vec<String>,
    ) -> Result<HashMap<String, ArtifactHubRegistryProviderResponse>> {
        let mut result = HashMap::new();

        for source in sources.iter() {
            let item = self.do_request(source).await?;
            result.insert(source.to_string(), item);
        }

        Ok(result)
    }

    async fn do_request(&self, source: &str) -> Result<ArtifactHubRegistryProviderResponse> {
        let (namespace, name) = source
            .split_once('/')
            .ok_or_else(|| anyhow!("Expect: {{namespace}}/{{package}}, got: {source}"))?;
        let url = format!("https://artifacthub.io/api/v1/packages/helm/{namespace}/{name}");
        let result: ArtifactHubRegistryProviderResponse =
            self.client.get(url).send().await?.json().await?;

        Ok(result)
    }
}
