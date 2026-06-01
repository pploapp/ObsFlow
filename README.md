# 🔀 ObsFlow

[![Rust](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org)
[![Version](https://img.shields.io/badge/version-0.1.0-blue.svg)](https://github.com/yourorg/obsflow)
[![License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

High-performance observability data router and pipeline engine written in Rust.

ObsFlow collects, transforms, and routes observability data (logs, metrics, traces) to any backend. It serves as a vendor-neutral alternative to proprietary observability pipelines.

## ✨ Features

- 📁 **File Input** — Tail log files asynchronously with backpressure
- ⌨️ **Stdin Input** — Read events line-by-line from standard input
- 🌐 **HTTP Input** — Receive JSON events via `POST /events` endpoint
- 🔍 **Filter Transform** — Drop events matching simple field conditions (`==`, `!=`, `contains`)
- ➕ **Add Fields Transform** — Enrich events with static metadata fields
- ➖ **Remove Fields Transform** — Strip unwanted metadata fields
- 🏷️ **Rename Fields Transform** — Rename metadata keys in-flight
- 🖨️ **Stdout Output** — Print events as JSON lines
- 📄 **File Output** — Write events as JSON lines with automatic 10MB rotation
- 🚀 **HTTP Output** — POST events to remote endpoints with retry logic
- 📊 **Self-Monitoring Metrics** — Prometheus-style `/metrics` endpoint
- ✅ **Config Validation** — Dry-run mode and startup validation with helpful errors
- 🛑 **Graceful Shutdown** — Handles `Ctrl+C` for clean shutdown
- 📝 **Structured Logging** — Built on `tracing` with `env-filter` support

## 🚀 Quick Start

### 1. Build

> **Note:** ObsFlow requires Rust 1.75+ and Cargo. Install Rust via [rustup](https://rustup.rs/):
> ```bash
> curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
> ```

```bash
cargo build --release
```

### 2. Create a Configuration File

```yaml
# config.yaml
sources:
  my_logs:
    type: file
    path: /var/log/app.log

transforms:
  no_debug:
    type: filter
    input: my_logs
    condition: 'level != "DEBUG"'

  add_env:
    type: add_fields
    input: no_debug
    fields:
      env: production
      service: api

sinks:
  console:
    type: stdout
    input: add_env

metrics:
  enabled: true
  port: 9090
```

### 3. Run

```bash
./target/release/obsflow --config config.yaml
```

Or with cargo:

```bash
cargo run -- --config config.yaml
```

### Validate Without Starting

```bash
./target/release/obsflow --config config.yaml --dry-run
```

## 🏗️ Architecture

```
┌─────────────┐     ┌──────────────┐     ┌─────────────┐
│   Source    │────▶│  Transform   │────▶│    Sink     │
│  (file)     │     │  (filter)    │     │  (stdout)   │
├─────────────┤     ├──────────────┤     ├─────────────┤
│   (stdin)   │     │ (add_fields) │     │   (file)    │
├─────────────┤     ├──────────────┤     ├─────────────┤
│   (http)    │     │(remove_fields│     │   (http)    │
└─────────────┘     ├──────────────┤     └─────────────┘
                    │(rename_fields│
                    └──────────────┘

All components run asynchronously on the Tokio runtime with
memory channels for backpressure and graceful shutdown.
```

## 🔧 Transform Reference

| Transform | Description | Required Config |
|-----------|-------------|-----------------|
| `filter` | Drop events that do not match the condition | `condition` |
| `add_fields` | Add static fields to event metadata | `fields` (map) |
| `remove_fields` | Remove specified fields from event metadata | `fields` (map, keys used) |
| `rename_fields` | Rename fields in event metadata | `rename_map` (map) |

### Filter Operators

- `==` — exact string/number/bool equality
- `!=` — negated equality
- `contains` — substring match for string fields

Example: `condition: 'level == "ERROR"'`

## 📋 Config Reference

### Sources

#### `file`

```yaml
sources:
  logs:
    type: file
    path: /var/log/app.log
```

#### `stdin`

```yaml
sources:
  pipe:
    type: stdin
```

#### `http`

```yaml
sources:
  api:
    type: http
    address: 0.0.0.0:8080
```

Events are accepted at `POST /events` with a JSON body.

### Transforms

#### `filter`

```yaml
transforms:
  only_errors:
    type: filter
    input: logs
    condition: 'level == "ERROR"'
```

#### `add_fields`

```yaml
transforms:
  enrich:
    type: add_fields
    input: logs
    fields:
      datacenter: us-east-1
      team: platform
```

#### `remove_fields`

```yaml
transforms:
  clean:
    type: remove_fields
    input: enrich
    fields:
      temp_id: ""      # values are ignored; only keys matter
      debug_flag: ""
```

#### `rename_fields`

```yaml
transforms:
  normalize:
    type: rename_fields
    input: clean
    rename_map:
      old_field: new_field
      legacy_tag: standard_tag
```

### Sinks

#### `stdout`

```yaml
sinks:
  console:
    type: stdout
    input: normalize
```

#### `file`

```yaml
sinks:
  archive:
    type: file
    input: normalize
    path: /var/log/obsflow/output.log
```

Files rotate automatically when they reach 10MB.

#### `http`

```yaml
sinks:
  remote:
    type: http
    input: normalize
    url: http://localhost:9200/_bulk
```

Failed requests are retried up to 3 times with exponential backoff.

### Metrics

```yaml
metrics:
  enabled: true
  port: 9090
```

When enabled, a Prometheus-style metrics endpoint is exposed at `GET /metrics`.

## 📁 Project Structure

```
obsflow/
├── Cargo.toml
├── config.yaml
├── README.md
├── docs/
│   └── architecture/
│       └── README.md
└── src/
    ├── main.rs
    ├── config.rs
    ├── event.rs
    ├── buffer.rs
    ├── pipeline.rs
    ├── metrics.rs
    ├── inputs/
    │   ├── mod.rs
    │   ├── file.rs
    │   ├── stdin.rs
    │   └── http.rs
    ├── transforms/
    │   ├── mod.rs
    │   ├── filter.rs
    │   ├── add_fields.rs
    │   ├── remove_fields.rs
    │   └── rename_fields.rs
    └── outputs/
        ├── mod.rs
        ├── stdout.rs
        ├── file.rs
        └── http.rs
```

## 🪵 Logging

Set the `RUST_LOG` environment variable to control log verbosity:

```bash
RUST_LOG=info cargo run -- --config config.yaml
```

Levels: `error`, `warn`, `info`, `debug`, `trace`

## 🗺️ Roadmap

- [x] Core pipeline engine (Rust + Tokio)
- [x] File, Stdin, and HTTP inputs
- [x] Filter, Add Fields, Remove Fields, Rename Fields transforms
- [x] Stdout, File, and HTTP outputs
- [x] Config validation and dry-run mode
- [x] Self-monitoring metrics endpoint
- [ ] OTLP (gRPC) input
- [ ] Syslog input
- [ ] Kafka input/output
- [ ] S3 output
- [ ] Elasticsearch output
- [ ] Lua transform support
- [ ] Hot config reload
- [ ] Disk-based buffering with WAL
- [ ] Sampling (head-based and tail-based)
- [ ] Docker image + Helm chart

## 🤝 Contributing

We welcome contributions! Please follow these steps:

1. **Fork** the repository and create a feature branch.
2. **Write tests** for any new functionality.
3. **Ensure `cargo clippy` and `cargo fmt` pass**.
4. **Open a Pull Request** with a clear description of the change.

### Development Setup

```bash
# Clone the repo
git clone https://github.com/yourorg/obsflow.git
cd obsflow

# Build and test
cargo build
cargo test

# Run with example config
cargo run -- --config config.yaml
```

## 📄 License

This project is licensed under the [MIT License](LICENSE).

---

*Built with Rust and Tokio for zero-GC, predictable-latency observability pipelines.*
