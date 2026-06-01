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
    async fn test_rename_single_field() {
        let transform = RenameFieldsTransform {
            rename_map: {
                let mut m = HashMap::new();
                m.insert("old".to_string(), "new".to_string());
                m
            },
        };
        let mut event = make_event();
        event.metadata.insert("old".to_string(), "value".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert!(!result.metadata.contains_key("old"));
        assert_eq!(result.metadata.get("new"), Some(&"value".to_string()));
    }

    #[tokio::test]
    async fn test_rename_multiple_fields() {
        let transform = RenameFieldsTransform {
            rename_map: {
                let mut m = HashMap::new();
                m.insert("a".to_string(), "x".to_string());
                m.insert("b".to_string(), "y".to_string());
                m
            },
        };
        let mut event = make_event();
        event.metadata.insert("a".to_string(), "1".to_string());
        event.metadata.insert("b".to_string(), "2".to_string());
        event.metadata.insert("c".to_string(), "3".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert!(!result.metadata.contains_key("a"));
        assert!(!result.metadata.contains_key("b"));
        assert_eq!(result.metadata.get("x"), Some(&"1".to_string()));
        assert_eq!(result.metadata.get("y"), Some(&"2".to_string()));
        assert_eq!(result.metadata.get("c"), Some(&"3".to_string()));
    }

    #[tokio::test]
    async fn test_rename_nonexistent_field() {
        let transform = RenameFieldsTransform {
            rename_map: {
                let mut m = HashMap::new();
                m.insert("missing".to_string(), "new".to_string());
                m
            },
        };
        let mut event = make_event();
        event.metadata.insert("existing".to_string(), "value".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("existing"), Some(&"value".to_string()));
        assert!(!result.metadata.contains_key("new"));
    }

    #[tokio::test]
    async fn test_rename_preserves_other_fields() {
        let transform = RenameFieldsTransform {
            rename_map: {
                let mut m = HashMap::new();
                m.insert("old".to_string(), "new".to_string());
                m
            },
        };
        let mut event = make_event();
        event.metadata.insert("old".to_string(), "value".to_string());
        event.metadata.insert("other".to_string(), "other_value".to_string());
        let result = transform.transform(event).await.unwrap().unwrap();
        assert_eq!(result.metadata.get("new"), Some(&"value".to_string()));
        assert_eq!(result.metadata.get("other"), Some(&"other_value".to_string()));
    }
}
