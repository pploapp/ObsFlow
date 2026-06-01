use std::collections::HashMap;

use anyhow::{Context, Result};
use tokio::sync::watch;

use crate::buffer::{self, EventReceiver, EventSender};
use crate::config::{Config, SinkConfig, SourceConfig, TransformConfig};
use crate::event::Event;
use crate::inputs::file::FileInput;
use crate::inputs::http::HttpInput;
use crate::inputs::stdin::StdinInput;
use crate::inputs::Input;
use crate::metrics::Metrics;
use crate::outputs::file::FileOutput;
use crate::outputs::http::HttpOutput;
use crate::outputs::stdout::StdoutOutput;
use crate::outputs::Output;
use crate::transforms::add_fields::AddFieldsTransform;
use crate::transforms::filter::FilterTransform;
use crate::transforms::remove_fields::RemoveFieldsTransform;
use crate::transforms::rename_fields::RenameFieldsTransform;
use crate::transforms::Transform;

pub struct Pipeline {
    config: Config,
    metrics: Metrics,
}

impl Pipeline {
    pub fn new(config: Config, metrics: Metrics) -> Self {
        Self { config, metrics }
    }

    pub async fn run(&self, shutdown: watch::Receiver<bool>) -> Result<()> {
        let mut handles = vec![];
        let mut senders: HashMap<String, EventSender> = HashMap::new();
        let mut receivers: HashMap<String, EventReceiver> = HashMap::new();

        // Create channels for all transforms and sinks
        for name in self.config.transforms.keys().chain(self.config.sinks.keys()) {
            let (tx, rx) = buffer::channel(1000);
            senders.insert(name.clone(), tx);
            receivers.insert(name.clone(), rx);
        }

        // Start sinks
        for (name, config) in &self.config.sinks {
            let rx = receivers
                .remove(name)
                .context(format!("Missing receiver for sink: {}", name))?;
            let sink = create_sink(config).await?;
            let mut shutdown_rx = shutdown.clone();
            let name = name.clone();
            let metrics = self.metrics.clone();
            handles.push(tokio::spawn(async move {
                run_sink(rx, sink, &name, shutdown_rx, metrics).await
            }));
        }

        // Start transforms
        for (name, config) in &self.config.transforms {
            let mut rx = receivers
                .remove(name)
                .context(format!("Missing receiver for transform: {}", name))?;
            let transform = create_transform(config)?;

            // Find the consumer of this transform's output
            let output_tx = find_consumer_tx(name, &self.config.sinks, &self.config.transforms, &senders);

            let mut shutdown_rx = shutdown.clone();
            let name = name.clone();
            let metrics = self.metrics.clone();
            handles.push(tokio::spawn(async move {
                if let Some(tx) = output_tx {
                    loop {
                        tokio::select! {
                            Some(event) = rx.recv() => {
                                match transform.transform(event).await {
                                    Ok(Some(event)) => {
                                        metrics.increment_processed();
                                        if tx.send(event).await.is_err() {
                                            tracing::debug!("Transform '{}' output channel closed", name);
                                            break;
                                        }
                                    }
                                    Ok(None) => {
                                        metrics.increment_processed();
                                    }
                                    Err(e) => {
                                        metrics.increment_errored();
                                        tracing::error!("Transform '{}' error: {}", name, e);
                                    }
                                }
                            }
                            _ = shutdown_rx.changed() => {
                                if *shutdown_rx.borrow() {
                                    tracing::info!("Shutting down transform: {}", name);
                                    break;
                                }
                            }
                            else => break,
                        }
                    }
                }
                Ok(())
            }));
        }

        // Start sources
        for (name, config) in &self.config.sources {
            let source = create_source(config, name.clone())?;

            let output_tx = find_consumer_tx(name, &self.config.sinks, &self.config.transforms, &senders);

            if let Some(tx) = output_tx {
                let mut shutdown_rx = shutdown.clone();
                handles.push(tokio::spawn(async move {
                    source.run(tx, shutdown_rx).await
                }));
            } else {
                tracing::warn!("Source '{}' has no connected consumers", name);
            }
        }

        // Wait for all tasks
        for handle in handles {
            if let Err(e) = handle.await {
                tracing::error!("Pipeline task error: {}", e);
            }
        }

        Ok(())
    }
}

fn find_consumer_tx(
    producer_name: &str,
    sinks: &HashMap<String, SinkConfig>,
    transforms: &HashMap<String, TransformConfig>,
    senders: &HashMap<String, EventSender>,
) -> Option<EventSender> {
    // Check if any sink takes this producer as input
    if let Some((sink_name, _)) = sinks.iter().find(|(_, c)| c.input == producer_name) {
        return senders.get(sink_name).cloned();
    }
    // Check if any transform takes this producer as input
    if let Some((transform_name, _)) = transforms.iter().find(|(_, c)| c.input == producer_name) {
        return senders.get(transform_name).cloned();
    }
    None
}

async fn run_sink(
    mut rx: EventReceiver,
    sink: Box<dyn Output>,
    name: &str,
    mut shutdown: watch::Receiver<bool>,
    metrics: Metrics,
) -> Result<()> {
    loop {
        tokio::select! {
            Some(event) = rx.recv() => {
                if let Err(e) = sink.write(event).await {
                    metrics.increment_errored();
                    tracing::error!("Sink '{}' write error: {}", name, e);
                } else {
                    metrics.increment_processed();
                }
            }
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    tracing::info!("Shutting down sink: {}", name);
                    break;
                }
            }
            else => break,
        }
    }
    Ok(())
}

fn create_source(config: &SourceConfig, source_name: String) -> Result<Box<dyn Input>> {
    match config.r#type.as_str() {
        "file" => {
            let path = config
                .path
                .as_ref()
                .context("File source requires 'path' configuration")?;
            Ok(Box::new(FileInput {
                path: path.clone(),
                source_name,
            }))
        }
        "stdin" => {
            Ok(Box::new(StdinInput { source_name }))
        }
        "http" => {
            let address = config
                .address
                .as_ref()
                .context("HTTP source requires 'address' configuration")?;
            Ok(Box::new(HttpInput {
                address: address.clone(),
                source_name,
            }))
        }
        _ => anyhow::bail!("Unknown source type: {}", config.r#type),
    }
}

fn create_transform(config: &TransformConfig) -> Result<Box<dyn Transform>> {
    match config.r#type.as_str() {
        "filter" => {
            let condition = config
                .condition
                .as_ref()
                .context("Filter transform requires 'condition' configuration")?;
            Ok(Box::new(FilterTransform {
                condition: condition.clone(),
            }))
        }
        "add_fields" => {
            Ok(Box::new(AddFieldsTransform {
                fields: config.fields.clone(),
            }))
        }
        "remove_fields" => {
            let field_names: Vec<String> = config.fields.keys().cloned().collect();
            Ok(Box::new(RemoveFieldsTransform {
                fields: field_names,
            }))
        }
        "rename_fields" => {
            Ok(Box::new(RenameFieldsTransform {
                rename_map: config.rename_map.clone(),
            }))
        }
        _ => anyhow::bail!("Unknown transform type: {}", config.r#type),
    }
}

async fn create_sink(config: &SinkConfig) -> Result<Box<dyn Output>> {
    match config.r#type.as_str() {
        "stdout" => Ok(Box::new(StdoutOutput)),
        "file" => {
            let path = config
                .path
                .as_ref()
                .context("File sink requires 'path' configuration")?;
            let output = FileOutput::new(path.into())
                .await
                .context("Failed to create file output")?;
            Ok(Box::new(output))
        }
        "http" => {
            let url = config
                .url
                .as_ref()
                .context("HTTP sink requires 'url' configuration")?;
            Ok(Box::new(HttpOutput::new(url.clone())))
        }
        _ => anyhow::bail!("Unknown sink type: {}", config.r#type),
    }
}
