use async_trait::async_trait;
use std::collections::HashMap;
use std::time::Duration;
use tokio::fs::File;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::sync::watch;

use anyhow::{Context, Result};
use chrono::Utc;
use serde_json::Value;

use crate::buffer::EventSender;
use crate::event::Event;
use crate::inputs::Input;

pub struct FileInput {
    pub path: String,
    pub source_name: String,
}

#[async_trait]
impl Input for FileInput {
    async fn run(
        &self,
        sender: EventSender,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let file = File::open(&self.path)
            .await
            .with_context(|| format!("Failed to open file: {}", self.path))?;

        let reader = BufReader::new(file);
        let mut lines = reader.lines();

        loop {
            tokio::select! {
                result = lines.next_line() => {
                    match result {
                        Ok(Some(line)) => {
                            let event = Event {
                                timestamp: Utc::now(),
                                source: self.source_name.clone(),
                                body: Value::String(line),
                                metadata: HashMap::new(),
                            };
                            if sender.send(event).await.is_err() {
                                tracing::debug!("Channel closed, stopping file input");
                                break;
                            }
                        }
                        Ok(None) => {
                            tokio::time::sleep(Duration::from_millis(500)).await;
                        }
                        Err(e) => {
                            tracing::error!("Error reading line from {}: {}", self.path, e);
                            break;
                        }
                    }
                }
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        tracing::info!("Shutting down file input: {}", self.path);
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}
