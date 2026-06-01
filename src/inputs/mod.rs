use async_trait::async_trait;
use tokio::sync::watch;

use crate::buffer::EventSender;
use anyhow::Result;

pub mod file;
pub mod http;
pub mod stdin;

#[async_trait]
pub trait Input: Send + Sync {
    async fn run(
        &self,
        sender: EventSender,
        shutdown: watch::Receiver<bool>,
    ) -> Result<()>;
}
