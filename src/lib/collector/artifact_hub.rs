use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde::Deserialize;
use walkdir::WalkDir;

#[derive(Debug)]
pub struct ArtifactHubProviderVersion {
    pub kind: String,
    pub namespace: String,
    pub name: String,
    pub version: String,
    pub path: PathBuf,
}

#[derive(Debug, Deserialize)]
struct VariablesFile {
    #[serde(default, rename = "variable")]
    variables: HashMap<String, VarBlock>,
}

#[derive(Debug, Deserialize)]
struct VarBlock {
    #[serde(default)]
    description: Option<String>,
}

pub struct ArtifactHubCollector {
    base_path: PathBuf,
}

impl ArtifactHubCollector {
    pub fn new(base_path: PathBuf) -> Self {
        Self { base_path }
    }

    pub fn collect(&self) -> Result<Vec<ArtifactHubProviderVersion>> {
        let mut result = Vec::new();

        for entry in WalkDir::new(&self.base_path) {
            let entry = entry?;
            let path = entry.path();

            if path.is_file()
                && let Some(file_name) = path.file_name()
                && file_name.eq_ignore_ascii_case("variables.tf")
            {
                let items = self.extract(path)?;
                result.extend(items);
            }
        }

        Ok(result)
    }

    fn extract(&self, path: &Path) -> Result<Vec<ArtifactHubProviderVersion>> {
        let content =
            std::fs::read_to_string(path).context(format!("Failed to read {}", path.display()))?;
        let file: VariablesFile =
            hcl::from_str(&content).context(format!("Failed to parse hcl {}", path.display()))?;

        let Some(variable) = file.variables.get("helm_version") else {
            return Ok(vec![]);
        };

        let description = variable.description.as_deref().ok_or_else(|| {
            anyhow!(
                "Variable 'helm_version' without description in {}",
                path.display()
            )
        })?;

        let Some(pos) = description.find("https://artifacthub.io/packages/") else {
            return Ok(vec![ArtifactHubProviderVersion {
                kind: "Unknown".to_string(),
                namespace: "Unknown".to_string(),
                name: "Unknown".to_string(),
                version: "Unknown".to_string(),
                path: path.to_path_buf(),
            }]);
        };

        let rest = &description[pos + "https://artifacthub.io/packages/".len()..];
        let mut parts = rest.split('/');

        let (Some(kind), Some(repo), Some(name)) = (parts.next(), parts.next(), parts.next())
        else {
            bail!(
                "Incomplete ArtifactHub url for 'helm_version' in {}",
                path.display()
            );
        };

        Ok(vec![ArtifactHubProviderVersion {
            kind: kind.to_string(),
            namespace: repo.to_string(),
            name: name.to_string(),
            version: "Unknown".to_string(), // TODO
            path: path.to_path_buf(),
        }])
    }
}
