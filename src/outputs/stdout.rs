use async_trait::async_trait;

use crate::event::Event;
use crate::outputs::Output;
use anyhow::Result;

pub struct StdoutOutput;

#[async_trait]
impl Output for StdoutOutput {
    async fn write(&self, event: Event) -> Result<()> {
        let json = serde_json::to_string(&event)?;
        println!("{}", json);
        Ok(())
    }
}
