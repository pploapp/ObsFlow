use async_trait::async_trait;

use crate::event::Event;
use anyhow::Result;

pub mod file;
pub mod http;
pub mod stdout;

#[async_trait]
pub trait Output: Send + Sync {
    async fn write(&self, event: Event) -> Result<()>;
}
