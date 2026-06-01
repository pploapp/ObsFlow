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
    async fn test_remove_single_field() {
        let transform = RemoveFieldsTransform {
            fields: vec!["secret".to_string()],
        };
        let mut event = make_event();
        event.metadata.insert("secret".to_string(), "password123".to_string());
        event.metadata.insert("keep".to_string(), "value".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert!(!result.metadata.contains_key("secret"));
        assert_eq!(result.metadata.get("keep"), Some(&"value".to_string()));
    }

    #[tokio::test]
    async fn test_remove_multiple_fields() {
        let transform = RemoveFieldsTransform {
            fields: vec!["a".to_string(), "b".to_string()],
        };
        let mut event = make_event();
        event.metadata.insert("a".to_string(), "1".to_string());
        event.metadata.insert("b".to_string(), "2".to_string());
        event.metadata.insert("c".to_string(), "3".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert!(!result.metadata.contains_key("a"));
        assert!(!result.metadata.contains_key("b"));
        assert_eq!(result.metadata.get("c"), Some(&"3".to_string()));
    }

    #[tokio::test]
    async fn test_remove_nonexistent_field() {
        let transform = RemoveFieldsTransform {
            fields: vec!["missing".to_string()],
        };
        let mut event = make_event();
        event.metadata.insert("existing".to_string(), "value".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("existing"), Some(&"value".to_string()));
    }

    #[tokio::test]
    async fn test_remove_all_fields() {
        let transform = RemoveFieldsTransform {
            fields: vec!["a".to_string(), "b".to_string()],
        };
        let mut event = make_event();
        event.metadata.insert("a".to_string(), "1".to_string());
        event.metadata.insert("b".to_string(), "2".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert!(result.metadata.is_empty());
    }
}
