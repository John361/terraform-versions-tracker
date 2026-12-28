use std::collections::HashMap;

use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ArtifactHubRegistryProviderResponse {
    pub name: String,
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
        let mut parts = source.splitn(3, '/');
        let (Some(kind), Some(namespace), Some(name)) = (parts.next(), parts.next(), parts.next())
        else {
            anyhow::bail!("Expected: {{kind}}/{{namespace}}/{{package}}, got: {source}");
        };
        let url = format!("https://artifacthub.io/api/v1/packages/{kind}/{namespace}/{name}");
        let result: ArtifactHubRegistryProviderResponse =
            self.client.get(url).send().await?.json().await?;

        Ok(result)
    }
}
