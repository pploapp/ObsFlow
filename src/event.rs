use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub timestamp: DateTime<Utc>,
    pub source: String,
    pub body: Value,
    pub metadata: HashMap<String, String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::HashMap;

    #[test]
    fn test_event_serialization() {
        let event = Event {
            timestamp: Utc::now(),
            source: "stdin".to_string(),
            body: json!({"message": "hello"}),
            metadata: {
                let mut m = HashMap::new();
                m.insert("level".to_string(), "INFO".to_string());
                m
            },
        };

        let json_str = serde_json::to_string(&event).expect("serialization failed");
        assert!(json_str.contains("stdin"));
        assert!(json_str.contains("hello"));
        assert!(json_str.contains("INFO"));
    }

    #[test]
    fn test_event_deserialization() {
        let json_str = r#"{"timestamp":"2024-01-15T10:30:00Z","source":"http","body":{"status":200},"metadata":{"region":"us-east-1"}}"#;
        let event: Event = serde_json::from_str(json_str).expect("deserialization failed");

        assert_eq!(event.source, "http");
        assert_eq!(event.body, json!({"status": 200}));
        assert_eq!(event.metadata.get("region"), Some(&"us-east-1".to_string()));
    }

    #[test]
    fn test_event_roundtrip() {
        let original = Event {
            timestamp: Utc::now(),
            source: "file".to_string(),
            body: json!({"count": 42}),
            metadata: {
                let mut m = HashMap::new();
                m.insert("env".to_string(), "test".to_string());
                m
            },
        };

        let json_str = serde_json::to_string(&original).expect("serialization failed");
        let deserialized: Event = serde_json::from_str(&json_str).expect("deserialization failed");

        assert_eq!(original.source, deserialized.source);
        assert_eq!(original.body, deserialized.body);
        assert_eq!(original.metadata, deserialized.metadata);
        // Timestamps may differ in sub-second precision due to JSON serialization
        assert_eq!(
            original.timestamp.format("%Y-%m-%dT%H:%M:%S").to_string(),
            deserialized.timestamp.format("%Y-%m-%dT%H:%M:%S").to_string()
        );
    }

    #[test]
    fn test_event_empty_metadata() {
        let event = Event {
            timestamp: Utc::now(),
            source: "stdin".to_string(),
            body: json!("simple string"),
            metadata: HashMap::new(),
        };

        let json_str = serde_json::to_string(&event).expect("serialization failed");
        let deserialized: Event = serde_json::from_str(&json_str).expect("deserialization failed");

        assert!(deserialized.metadata.is_empty());
        assert_eq!(deserialized.body, json!("simple string"));
    }

    #[test]
    fn test_event_yaml_serialization() {
        let event = Event {
            timestamp: Utc::now(),
            source: "stdin".to_string(),
            body: json!({"message": "test"}),
            metadata: {
                let mut m = HashMap::new();
                m.insert("level".to_string(), "DEBUG".to_string());
                m
            },
        };

        let yaml_str = serde_yaml::to_string(&event).expect("YAML serialization failed");
        assert!(yaml_str.contains("stdin"));
        assert!(yaml_str.contains("test"));
        assert!(yaml_str.contains("DEBUG"));
    }
}
