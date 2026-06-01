use async_trait::async_trait;
use std::collections::HashMap;

use anyhow::Result;

use crate::event::Event;
use crate::transforms::Transform;

pub struct AddFieldsTransform {
    pub fields: HashMap<String, String>,
}

#[async_trait]
impl Transform for AddFieldsTransform {
    async fn transform(&self, mut event: Event) -> Result<Option<Event>> {
        for (key, value) in &self.fields {
            event.metadata.insert(key.clone(), value.clone());
        }
        Ok(Some(event))
    }
}
