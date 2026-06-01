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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::Value;
    use std::collections::HashMap;

    fn make_event() -> Event {
        Event {
            timestamp: Utc::now(),
            source: "test".to_string(),
            body: Value::Null,
            metadata: HashMap::new(),
        }
    }

    #[tokio::test]
    async fn test_add_single_field() {
        let transform = AddFieldsTransform {
            fields: {
                let mut m = HashMap::new();
                m.insert("env".to_string(), "production".to_string());
                m
            },
        };
        let event = make_event();
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("env"), Some(&"production".to_string()));
    }

    #[tokio::test]
    async fn test_add_multiple_fields() {
        let transform = AddFieldsTransform {
            fields: {
                let mut m = HashMap::new();
                m.insert("env".to_string(), "production".to_string());
                m.insert("region".to_string(), "us-east-1".to_string());
                m
            },
        };
        let event = make_event();
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("env"), Some(&"production".to_string()));
        assert_eq!(result.metadata.get("region"), Some(&"us-east-1".to_string()));
    }

    #[tokio::test]
    async fn test_add_fields_preserves_existing() {
        let transform = AddFieldsTransform {
            fields: {
                let mut m = HashMap::new();
                m.insert("env".to_string(), "production".to_string());
                m
            },
        };
        let mut event = make_event();
        event.metadata.insert("existing".to_string(), "value".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("existing"), Some(&"value".to_string()));
        assert_eq!(result.metadata.get("env"), Some(&"production".to_string()));
    }

    #[tokio::test]
    async fn test_add_fields_overwrites_existing() {
        let transform = AddFieldsTransform {
            fields: {
                let mut m = HashMap::new();
                m.insert("env".to_string(), "production".to_string());
                m
            },
        };
        let mut event = make_event();
        event.metadata.insert("env".to_string(), "staging".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("env"), Some(&"production".to_string()));
    }
}
