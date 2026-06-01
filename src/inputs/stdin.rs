use async_trait::async_trait;
use std::collections::HashMap;
use tokio::io::{self, AsyncBufReadExt, BufReader};
use tokio::sync::watch;

use anyhow::{Context, Result};
use chrono::Utc;
use serde_json::Value;

use crate::buffer::EventSender;
use crate::event::Event;
use crate::inputs::Input;

pub struct StdinInput {
    pub source_name: String,
}

#[async_trait]
impl Input for StdinInput {
    async fn run(
        &self,
        sender: EventSender,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let stdin = io::stdin();
        let reader = BufReader::new(stdin);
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
                                tracing::debug!("Channel closed, stopping stdin input");
                                break;
                            }
                        }
                        Ok(None) => {
                            tracing::debug!("Stdin closed, stopping stdin input");
                            break;
                        }
                        Err(e) => {
                            tracing::error!("Error reading line from stdin: {}", e);
                            break;
                        }
                    }
                }
                _ = shutdown.changed() => {
                    if *shutdown.borrow() {
                        tracing::info!("Shutting down stdin input");
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}
