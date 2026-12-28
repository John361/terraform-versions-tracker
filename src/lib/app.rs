use std::collections::HashMap;

use anyhow::Result;

use crate::cli::{Cli, Commands};
use crate::collector::{ArtifactHubCollector, ArtifactHubProviderVersion, TerraformCollector};
use crate::printer::{ArtifactHubTablePrinter, TerraformTablePrinter};
use crate::registry::{ArtifactHubRegistryClient, TerraformRegistryClient};
use crate::tracing::init_tracing;

pub async fn run() -> Result<()> {
    init_tracing();

    let cli = Cli::load();

    match cli.command {
        Commands::Terraform => {
            let collector = TerraformCollector::new(cli.path);
            let collect = collector.collect()?;
            let sources = collect.keys().cloned().collect::<Vec<String>>();

            let registry_client = TerraformRegistryClient::new();
            let registry_responses = registry_client.do_requests(sources).await?;

            let printer = TerraformTablePrinter::default();
            let reports = printer.build_reports(collect, registry_responses);
            let table = printer.build_table(reports);

            println!("{table}");
        }

        Commands::ArtifactHub => {
            let collector = ArtifactHubCollector::new(cli.path);
            let collect = collector.collect()?;
            let sources = collect
                .iter()
                .filter(|item| !item.kind.eq("Unknown"))
                .map(|item| format!("{}/{}/{}", item.kind, item.namespace, item.name))
                .collect::<Vec<String>>();
            let local: HashMap<String, Vec<ArtifactHubProviderVersion>> =
                collect.into_iter().fold(HashMap::new(), |mut acc, item| {
                    let key = format!("{}/{}/{}", item.kind, item.namespace, item.name);
                    acc.entry(key).or_default().push(item);
                    acc
                });

            let registry_client = ArtifactHubRegistryClient::new();
            let registry_responses = registry_client.do_requests(sources).await?;

            let printer = ArtifactHubTablePrinter::default();
            let reports = printer.build_reports(local, registry_responses);
            let table = printer.build_table(reports);

            println!("{table}");
        }
    }

    Ok(())
}
