use async_trait::async_trait;

use anyhow::Result;

use crate::event::Event;
use crate::transforms::Transform;

pub struct RemoveFieldsTransform {
    pub fields: Vec<String>,
}

#[async_trait]
impl Transform for RemoveFieldsTransform {
    async fn transform(&self, mut event: Event) -> Result<Option<Event>> {
        for field in &self.fields {
            event.metadata.remove(field);
        }
        Ok(Some(event))
    }
}
