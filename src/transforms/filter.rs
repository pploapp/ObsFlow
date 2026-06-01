use async_trait::async_trait;

use crate::event::Event;
use crate::transforms::Transform;
use anyhow::Result;
use serde_json::Value;

pub struct FilterTransform {
    pub condition: String,
}

#[async_trait]
impl Transform for FilterTransform {
    async fn transform(&self, event: Event) -> Result<Option<Event>> {
        if evaluate_condition(&self.condition, &event) {
            Ok(Some(event))
        } else {
            Ok(None)
        }
    }
}

fn evaluate_condition(condition: &str, event: &Event) -> bool {
    let condition = condition.trim();

    if let Some((field, op, value)) = parse_condition(condition) {
        let field_value = get_field_value(event, field);
        match op {
            "==" => compare_equal(&field_value, value),
            "!=" => !compare_equal(&field_value, value),
            "contains" => {
                if let Some(Value::String(s)) = field_value {
                    s.contains(value)
                } else {
                    false
                }
            }
            _ => true,
        }
    } else {
        true
    }
}

fn parse_condition(condition: &str) -> Option<(&str, &str, &str)> {
    for op in ["!=", "==", "contains"] {
        if let Some(pos) = condition.find(op) {
            let field = condition[..pos].trim();
            let value = condition[pos + op.len()..].trim();
            let value = value.trim_matches('"');
            return Some((field, op, value));
        }
    }
    None
}

fn get_field_value(event: &Event, field: &str) -> Option<Value> {
    if let Some(v) = event.metadata.get(field) {
        return Some(Value::String(v.clone()));
    }
    if let Value::Object(map) = &event.body {
        map.get(field).cloned()
    } else if field == "body" {
        Some(event.body.clone())
    } else {
        None
    }
}

fn compare_equal(field_value: &Option<Value>, expected: &str) -> bool {
    match field_value {
        Some(Value::String(s)) => s == expected,
        Some(Value::Number(n)) => {
            if let Ok(num) = expected.parse::<f64>() {
                n.as_f64() == Some(num)
            } else {
                false
            }
        }
        Some(Value::Bool(b)) => {
            if let Ok(expected_bool) = expected.parse::<bool>() {
                *b == expected_bool
            } else {
                false
            }
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use serde_json::json;
    use std::collections::HashMap;

    fn make_event(metadata: HashMap<String, String>, body: Value) -> Event {
        Event {
            timestamp: Utc::now(),
            source: "test".to_string(),
            body,
            metadata,
        }
    }

    #[test]
    fn test_evaluate_condition_equal_string() {
        let mut metadata = HashMap::new();
        metadata.insert("level".to_string(), "ERROR".to_string());
        let event = make_event(metadata, json!(null));

        assert!(evaluate_condition("level == \"ERROR\"", &event));
        assert!(!evaluate_condition("level == \"INFO\"", &event));
    }

    #[test]
    fn test_evaluate_condition_not_equal() {
        let mut metadata = HashMap::new();
        metadata.insert("level".to_string(), "ERROR".to_string());
        let event = make_event(metadata, json!(null));

        assert!(evaluate_condition("level != \"INFO\"", &event));
        assert!(!evaluate_condition("level != \"ERROR\"", &event));
    }

    #[test]
    fn test_evaluate_condition_contains() {
        let mut metadata = HashMap::new();
        metadata.insert("message".to_string(), "user login failed".to_string());
        let event = make_event(metadata, json!(null));

        assert!(evaluate_condition("message contains \"login\"", &event));
        assert!(!evaluate_condition("message contains \"logout\"", &event));
    }

    #[test]
    fn test_evaluate_condition_missing_field() {
        let event = make_event(HashMap::new(), json!(null));

        // Missing field should not match == or !=
        assert!(!evaluate_condition("level == \"ERROR\"", &event));
        assert!(evaluate_condition("level != \"ERROR\"", &event));
    }

    #[test]
    fn test_evaluate_condition_numeric_comparison() {
        let body = json!({"status": 404});
        let event = make_event(HashMap::new(), body);

        assert!(evaluate_condition("status == \"404\"", &event));
        assert!(!evaluate_condition("status == \"200\"", &event));
    }

    #[test]
    fn test_evaluate_condition_boolean() {
        let body = json!({"active": true});
        let event = make_event(HashMap::new(), body);

        assert!(evaluate_condition("active == \"true\"", &event));
        assert!(!evaluate_condition("active == \"false\"", &event));
    }

    #[test]
    fn test_evaluate_condition_body_field() {
        let body = json!({"name": "test"});
        let event = make_event(HashMap::new(), body);

        assert!(evaluate_condition("name == \"test\"", &event));
    }

    #[test]
    fn test_evaluate_condition_unknown_operator_defaults_true() {
        let mut metadata = HashMap::new();
        metadata.insert("level".to_string(), "ERROR".to_string());
        let event = make_event(metadata, json!(null));

        // Unknown operator should default to true (pass through)
        assert!(evaluate_condition("level > \"ERROR\"", &event));
    }

    #[test]
    fn test_evaluate_condition_unparseable_defaults_true() {
        let event = make_event(HashMap::new(), json!(null));

        // Unparseable condition should default to true
        assert!(evaluate_condition("not a condition", &event));
    }
}
