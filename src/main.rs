use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;
use tokio::sync::watch;
use tracing_subscriber::EnvFilter;

pub mod buffer;
pub mod config;
pub mod event;
pub mod inputs;
pub mod metrics;
pub mod outputs;
pub mod pipeline;
pub mod transforms;

use config::Config;
use metrics::{start_metrics_server, Metrics};
use pipeline::Pipeline;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Parser)]
#[command(name = "obsflow")]
#[command(about = "High-performance observability data router and pipeline engine")]
#[command(version = VERSION)]
struct Cli {
    #[arg(short, long, value_name = "FILE")]
    config: PathBuf,

    #[arg(long, help = "Validate configuration without starting the pipeline")]
    dry_run: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let cli = Cli::parse();

    let config_content = tokio::fs::read_to_string(&cli.config)
        .await
        .with_context(|| format!("Failed to read config file: {}", cli.config.display()))?;
    let config: Config = serde_yaml::from_str(&config_content)
        .with_context(|| "Failed to parse YAML configuration")?;

    // Validate configuration
    if let Err(e) = config.validate() {
        tracing::error!("{}", e);
        anyhow::bail!("Configuration validation failed. Please fix the errors above and try again.");
    }

    if cli.dry_run {
        tracing::info!("Configuration is valid. Dry run complete — pipeline not started.");
        return Ok(());
    }

    let (shutdown_tx, shutdown_rx) = watch::channel(false);
    let metrics = Metrics::new();

    // Start metrics server if enabled
    let metrics_handle = if config.metrics.enabled {
        let port = config.metrics.port;
        let metrics_clone = metrics.clone();
        Some(tokio::spawn(async move {
            if let Err(e) = start_metrics_server(port, metrics_clone).await {
                tracing::error!("Metrics server error: {}", e);
            }
        }))
    } else {
        None
    };

    let pipeline = Pipeline::new(config, metrics);

    // Handle Ctrl+C for graceful shutdown
    let shutdown_tx_clone = shutdown_tx.clone();
    tokio::spawn(async move {
        if tokio::signal::ctrl_c().await.is_ok() {
            tracing::info!("Received Ctrl+C, initiating graceful shutdown...");
            let _ = shutdown_tx_clone.send(true);
        }
    });

    pipeline.run(shutdown_rx).await?;

    // Gracefully shutdown metrics server
    if let Some(handle) = metrics_handle {
        handle.abort();
    }

    tracing::info!("ObsFlow shutdown complete");
    Ok(())
}
