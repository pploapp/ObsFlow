use std::fs;
use std::path::PathBuf;

use obsflow::config::Config;

fn create_temp_config() -> PathBuf {
    let config_yaml = r#"
sources:
  stdin:
    type: stdin
transforms:
  filter_debug:
    type: filter
    input: stdin
    condition: 'level != "DEBUG"'
sinks:
  stdout:
    type: stdout
    input: filter_debug
"#;

    let temp_dir = std::env::temp_dir().join("obsflow_test");
    fs::create_dir_all(&temp_dir).expect("Failed to create temp dir");
    let config_path = temp_dir.join("test_config.yaml");
    fs::write(&config_path, config_yaml).expect("Failed to write temp config");
    config_path
}

#[test]
fn test_pipeline_config_validates() {
    let config_path = create_temp_config();
    let config_content = fs::read_to_string(&config_path).expect("Failed to read config");
    let config: Config = serde_yaml::from_str(&config_content).expect("Failed to parse YAML");

    let result = config.validate();
    assert!(result.is_ok(), "Pipeline config should validate: {:?}", result);
}

#[test]
fn test_pipeline_config_structure() {
    let config_path = create_temp_config();
    let config_content = fs::read_to_string(&config_path).expect("Failed to read config");
    let config: Config = serde_yaml::from_str(&config_content).expect("Failed to parse YAML");

    assert!(config.sources.contains_key("stdin"));
    assert!(config.transforms.contains_key("filter_debug"));
    assert!(config.sinks.contains_key("stdout"));

    let stdin = config.sources.get("stdin").unwrap();
    assert_eq!(stdin.r#type, "stdin");

    let filter = config.transforms.get("filter_debug").unwrap();
    assert_eq!(filter.r#type, "filter");
    assert_eq!(filter.input, "stdin");
    assert_eq!(filter.condition.as_ref().unwrap(), "level != \"DEBUG\"");

    let stdout = config.sinks.get("stdout").unwrap();
    assert_eq!(stdout.r#type, "stdout");
    assert_eq!(stdout.input, "filter_debug");
}
