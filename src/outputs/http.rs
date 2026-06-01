use async_trait::async_trait;
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::Client;

use crate::event::Event;
use crate::outputs::Output;

pub struct HttpOutput {
    pub url: String,
    client: Client,
}

impl HttpOutput {
    pub fn new(url: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self { url, client }
    }
}

#[async_trait]
impl Output for HttpOutput {
    async fn write(&self, event: Event) -> Result<()> {
        let payload = serde_json::to_value(&event)
            .context("Failed to serialize event to JSON")?;

        let mut last_error = None;

        for attempt in 1..=3 {
            match self
                .client
                .post(&self.url)
                .json(&payload)
                .send()
                .await
            {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        return Ok(());
                    } else {
                        let body = response
                            .text()
                            .await
                            .unwrap_or_else(|_| "<unable to read body>".to_string());
                        last_error = Some(anyhow::anyhow!(
                            "HTTP output returned non-success status {}: {}",
                            status,
                            body
                        ));
                    }
                }
                Err(e) => {
                    last_error = Some(anyhow::anyhow!("HTTP output request failed: {}", e));
                }
            }

            if attempt < 3 {
                let delay = Duration::from_millis(100 * attempt as u64);
                tracing::warn!(
                    "HTTP output attempt {}/{} failed, retrying in {:?}...",
                    attempt,
                    3,
                    delay
                );
                tokio::time::sleep(delay).await;
            }
        }

        Err(last_error.unwrap_or_else(|| anyhow::anyhow!("HTTP output failed after 3 attempts")))
            .with_context(|| format!("Failed to send event to HTTP endpoint: {}", self.url))
    }
}
