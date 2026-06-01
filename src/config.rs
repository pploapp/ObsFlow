use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub sources: HashMap<String, SourceConfig>,
    pub transforms: HashMap<String, TransformConfig>,
    pub sinks: HashMap<String, SinkConfig>,
    #[serde(default)]
    pub metrics: MetricsConfig,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct MetricsConfig {
    #[serde(default = "default_metrics_port")]
    pub port: u16,
    #[serde(default)]
    pub enabled: bool,
}

fn default_metrics_port() -> u16 {
    9090
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SourceConfig {
    pub r#type: String,
    pub path: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransformConfig {
    pub r#type: String,
    pub input: String,
    pub condition: Option<String>,
    #[serde(default)]
    pub fields: HashMap<String, String>,
    #[serde(default)]
    pub rename_map: HashMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SinkConfig {
    pub r#type: String,
    pub input: String,
    pub path: Option<String>,
    pub url: Option<String>,
}

impl Config {
    pub fn validate(&self) -> anyhow::Result<()> {
        let mut errors: Vec<String> = vec![];

        // 1. Validate all source types are known and required fields exist
        for (name, source) in &self.sources {
            match source.r#type.as_str() {
                "file" => {
                    if source.path.is_none() || source.path.as_ref().unwrap().is_empty() {
                        errors.push(format!(
                            "Source '{}' (type='file') requires a non-empty 'path' field",
                            name
                        ));
                    }
                }
                "http" => {
                    if source.address.is_none() || source.address.as_ref().unwrap().is_empty() {
                        errors.push(format!(
                            "Source '{}' (type='http') requires a non-empty 'address' field",
                            name
                        ));
                    }
                }
                "stdin" => {
                    // stdin has no required fields
                }
                _ => {
                    errors.push(format!(
                        "Source '{}' has unknown type '{}'",
                        name, source.r#type
                    ));
                }
            }
        }

        // 2. Validate all transform types are known
        for (name, transform) in &self.transforms {
            match transform.r#type.as_str() {
                "filter" => {
                    if transform.condition.is_none() || transform.condition.as_ref().unwrap().is_empty() {
                        errors.push(format!(
                            "Transform '{}' (type='filter') requires a non-empty 'condition' field",
                            name
                        ));
                    }
                }
                "add_fields" => {
                    if transform.fields.is_empty() {
                        errors.push(format!(
                            "Transform '{}' (type='add_fields') requires a non-empty 'fields' map",
                            name
                        ));
                    }
                }
                "remove_fields" => {
                    if transform.fields.is_empty() {
                        errors.push(format!(
                            "Transform '{}' (type='remove_fields') requires a non-empty 'fields' map (use keys only)",
                            name
                        ));
                    }
                }
                "rename_fields" => {
                    if transform.rename_map.is_empty() {
                        errors.push(format!(
                            "Transform '{}' (type='rename_fields') requires a non-empty 'rename_map'",
                            name
                        ));
                    }
                }
                _ => {
                    errors.push(format!(
                        "Transform '{}' has unknown type '{}'",
                        name, transform.r#type
                    ));
                }
            }
        }

        // 3. Validate all sink types are known and required fields exist
        for (name, sink) in &self.sinks {
            match sink.r#type.as_str() {
                "stdout" => {
                    // stdout has no required fields
                }
                "file" => {
                    if sink.path.is_none() || sink.path.as_ref().unwrap().is_empty() {
                        errors.push(format!(
                            "Sink '{}' (type='file') requires a non-empty 'path' field",
                            name
                        ));
                    }
                }
                "http" => {
                    if sink.url.is_none() || sink.url.as_ref().unwrap().is_empty() {
                        errors.push(format!(
                            "Sink '{}' (type='http') requires a non-empty 'url' field",
                            name
                        ));
                    }
                }
                _ => {
                    errors.push(format!(
                        "Sink '{}' has unknown type '{}'",
                        name, sink.r#type
                    ));
                }
            }
        }

        // 4. Validate that every transform/sink input references an existing source or transform
        let valid_inputs: std::collections::HashSet<String> = self
            .sources
            .keys()
            .chain(self.transforms.keys())
            .cloned()
            .collect();

        for (name, transform) in &self.transforms {
            if !valid_inputs.contains(&transform.input) {
                errors.push(format!(
                    "Transform '{}' references unknown input '{}'",
                    name, transform.input
                ));
            }
        }

        for (name, sink) in &self.sinks {
            if !valid_inputs.contains(&sink.input) {
                errors.push(format!(
                    "Sink '{}' references unknown input '{}'",
                    name, sink.input
                ));
            }
        }

        if errors.is_empty() {
            Ok(())
        } else {
            let message = format!("Configuration validation failed with {} error(s):\n  - {}",
                errors.len(),
                errors.join("\n  - ")
            );
            Err(anyhow::anyhow!(message))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_config(yaml: &str) -> Config {
        serde_yaml::from_str(yaml).expect("Failed to parse YAML config")
    }

    #[test]
    fn test_valid_config_passes() {
        let yaml = r#"
sources:
  stdin:
    type: stdin
transforms:
  filter_errors:
    type: filter
    input: stdin
    condition: 'level == "ERROR"'
sinks:
  stdout:
    type: stdout
    input: filter_errors
"#;
        let config = parse_config(yaml);
        assert!(config.validate().is_ok());
    }

    #[test]
    fn test_missing_required_fields_fails() {
        let yaml = r#"
sources:
  file_src:
    type: file
transforms:
  filter_errors:
    type: filter
    input: file_src
    condition: 'level == "ERROR"'
sinks:
  stdout:
    type: stdout
    input: filter_errors
"#;
        let config = parse_config(yaml);
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("file_src"));
        assert!(err.contains("path"));
    }

    #[test]
    fn test_unknown_source_type_fails() {
        let yaml = r#"
sources:
  kafka:
    type: kafka
    address: localhost:9092
transforms:
  t1:
    type: filter
    input: kafka
    condition: 'true'
sinks:
  stdout:
    type: stdout
    input: t1
"#;
        let config = parse_config(yaml);
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("kafka"));
        assert!(err.contains("unknown type"));
    }

    #[test]
    fn test_unknown_transform_type_fails() {
        let yaml = r#"
sources:
  stdin:
    type: stdin
transforms:
  remap:
    type: remap
    input: stdin
    source: '.level = "INFO"'
sinks:
  stdout:
    type: stdout
    input: remap
"#;
        let config = parse_config(yaml);
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("remap"));
        assert!(err.contains("unknown type"));
    }

    #[test]
    fn test_unknown_sink_type_fails() {
        let yaml = r#"
sources:
  stdin:
    type: stdin
transforms:
  t1:
    type: filter
    input: stdin
    condition: 'true'
sinks:
  es:
    type: elasticsearch
    input: t1
    url: http://localhost:9200
"#;
        let config = parse_config(yaml);
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("elasticsearch"));
        assert!(err.contains("unknown type"));
    }

    #[test]
    fn test_broken_pipeline_reference_fails() {
        let yaml = r#"
sources:
  stdin:
    type: stdin
transforms:
  filter_errors:
    type: filter
    input: nonexistent
    condition: 'level == "ERROR"'
sinks:
  stdout:
    type: stdout
    input: filter_errors
"#;
        let config = parse_config(yaml);
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("filter_errors"));
        assert!(err.contains("nonexistent"));
    }

    #[test]
    fn test_sink_broken_pipeline_reference_fails() {
        let yaml = r#"
sources:
  stdin:
    type: stdin
transforms:
  t1:
    type: filter
    input: stdin
    condition: 'true'
sinks:
  stdout:
    type: stdout
    input: missing_transform
"#;
        let config = parse_config(yaml);
        let result = config.validate();
        assert!(result.is_err());
        let err = result.unwrap_err().to_string();
        assert!(err.contains("stdout"));
        assert!(err.contains("missing_transform"));
    }

    #[test]
    fn test_valid_config_with_all_types_passes() {
        let yaml = r#"
sources:
  stdin:
    type: stdin
  file_src:
    type: file
    path: /tmp/test.log
  http_src:
    type: http
    address: 0.0.0.0:8080
transforms:
  filter_errors:
    type: filter
    input: stdin
    condition: 'level == "ERROR"'
  add_env:
    type: add_fields
    input: file_src
    fields:
      env: production
  remove_secret:
    type: remove_fields
    input: http_src
    fields:
      password: ""
  rename_host:
    type: rename_fields
    input: add_env
    rename_map:
      hostname: host
  pass_through:
    type: filter
    input: remove_secret
    condition: 'true'
sinks:
  stdout:
    type: stdout
    input: filter_errors
  file_out:
    type: file
    input: rename_host
    path: /tmp/out.log
  http_out:
    type: http
    input: pass_through
    url: http://localhost:8081/events
"#;
        let config = parse_config(yaml);
        assert!(config.validate().is_ok());
    }
}
