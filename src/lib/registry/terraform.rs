use std::collections::HashMap;

use anyhow::{Result, anyhow};
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct TerraformRegistryProviderResponse {
    pub version: String,
}

pub struct TerraformRegistryClient {
    client: Client,
}

impl TerraformRegistryClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
        }
    }

    pub async fn do_requests(
        &self,
        sources: Vec<String>,
    ) -> Result<HashMap<String, TerraformRegistryProviderResponse>> {
        let mut result = HashMap::new();

        for source in sources.iter() {
            let item = self.do_request(source).await?;
            result.insert(source.to_string(), item);
        }

        Ok(result)
    }

    async fn do_request(&self, source: &str) -> Result<TerraformRegistryProviderResponse> {
        let (namespace, name) = source
            .split_once('/')
            .ok_or_else(|| anyhow!("Expect: {{repo}}/{{package}}, got: {source}"))?;
        let url = format!("https://registry.terraform.io/v1/providers/{namespace}/{name}");
        let result: TerraformRegistryProviderResponse =
            self.client.get(url).send().await?.json().await?;

        Ok(result)
    }
}
