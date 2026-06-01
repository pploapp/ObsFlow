use async_trait::async_trait;

use crate::event::Event;
use anyhow::Result;

pub mod add_fields;
pub mod filter;
pub mod remove_fields;
pub mod rename_fields;

#[async_trait]
pub trait Transform: Send + Sync {
    async fn transform(&self, event: Event) -> Result<Option<Event>>;
}
