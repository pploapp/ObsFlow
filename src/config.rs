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
