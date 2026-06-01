use async_trait::async_trait;
use std::collections::HashMap;

use anyhow::Result;

use crate::event::Event;
use crate::transforms::Transform;

pub struct RenameFieldsTransform {
    pub rename_map: HashMap<String, String>,
}

#[async_trait]
impl Transform for RenameFieldsTransform {
    async fn transform(&self, mut event: Event) -> Result<Option<Event>> {
        for (old_name, new_name) in &self.rename_map {
            if let Some(value) = event.metadata.remove(old_name) {
                event.metadata.insert(new_name.clone(), value);
            }
        }
        Ok(Some(event))
    }
}
