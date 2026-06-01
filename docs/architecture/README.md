# ObsFlow — Observability Data Router & Pipeline Engine

## Overview

ObsFlow is an open-source, high-performance observability pipeline that collects, transforms, and routes logs, metrics, and traces to any backend. It serves as a vendor-neutral alternative to proprietary observability pipelines (Cribl, Splunk HEC routing, Datadog Agent) and a powerful complement to OpenTelemetry.

## Functional Requirements

1. **Multi-Modal Ingestion**: Accept logs, metrics, and traces via multiple protocols (OTLP, Fluent Bit, Syslog, Promtail, StatsD, HTTP JSON)
2. **Transform Engine**: Filter, parse, enrich, and mutate observability data with a domain-specific language (DSL)
3. **Intelligent Routing**: Route data to multiple destinations based on content, source, or metadata rules
4. **Buffering & Backpressure**: Disk-based buffering with configurable retention; automatic backpressure handling
5. **Schema Normalization**: Convert any input format to OTLP (OpenTelemetry Protocol) or custom schemas
6. **Sampling**: Configurable head-based and tail-based sampling for high-volume traces
7. **Metrics Aggregation**: In-pipeline aggregation (counters, histograms, gauges) to reduce backend load
8. **Health & Monitoring**: Self-monitoring metrics, pipeline lag alerts, throughput dashboards

## Non-Functional Requirements

1. **Performance**: Ingest > 100K events/sec per node with < 1ms latency overhead
2. **Resource Efficiency**: < 500MB RAM, < 1 CPU core for 10K events/sec baseline
3. **Reliability**: Zero data loss with disk buffering; at-least-once delivery guarantees
4. **Horizontal Scalability**: Stateless nodes behind load balancer; partition-aware routing
5. **Operational Simplicity**: Single binary, config-as-code (YAML), hot-reload without restarts

## Architecture

### High-Level Design

```
┌─────────────────────────────────────────────────────────────┐
│                        Input Layer                           │
│  OTLP │ Fluent Bit │ Syslog │ HTTP │ Kafka │ File Tail      │
└────────────────────────┬──────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                      Processing Layer                        │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │
│  │  Parse   │──▶│ Transform│──▶│ Enrich   │──▶│ Route    │  │
│  │          │  │  (DSL)   │  │          │  │          │  │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │
│         │           │             │            │           │
│         ▼           ▼             ▼            ▼           │
│  ┌──────────┐  ┌──────────┐  ┌──────────┐  ┌──────────┐  │
│  │  Sampling│  │  Filter  │  │ Metrics  │  │  Buffer  │  │
│  │          │  │          │  │  Agg     │  │          │  │
│  └──────────┘  └──────────┘  └──────────┘  └──────────┘  │
└────────────────────────┬──────────────────────────────────────┘
                         │
                         ▼
┌─────────────────────────────────────────────────────────────┐
│                       Output Layer                         │
│  OTLP │ Elasticsearch │ Prometheus │ S3 │ Kafka │ Datadog │
└─────────────────────────────────────────────────────────────┘
```

### Components

1. **Input Adapters**: Pluggable receivers for different protocols. Each adapter normalizes to internal event format.
2. **Pipeline Engine**: Tokio-based async runtime (Rust) or Node.js worker threads. Manages flow control.
3. **Transform DSL**: Lua or VRL (Vector Remap Language)-inspired scripting for mutations.
4. **Router**: Rule engine matching events to output destinations using metadata/content patterns.
5. **Buffer Manager**: Ring buffer + disk spillover. WAL (Write-Ahead Log) for crash recovery.
6. **Output Adapters**: Pluggable senders with batching, compression, and retry logic.
7. **Control Plane**: Optional HTTP API for dynamic config updates, pipeline introspection.

## Technology Stack

- **Runtime**: Rust (Tokio async runtime) — chosen for zero-GC pause, predictable latency, and small binary size
- **Config**: YAML with JSON Schema validation; hot-reload via inotify/config endpoint
- **Transforms**: Embedded Lua (mlua) or native Rust functions
- **Serialization**: Protocol Buffers (OTLP), JSON, msgpack
- **Buffer**: Memory-mapped files (memmap2) with CRC32 checksums
- **Observability**: Self-instrumentation via OpenTelemetry + Prometheus metrics endpoint

## ADRs

### ADR-001: Why Rust over Go or Node.js

Observability pipelines are latency-sensitive infrastructure. Rust provides:
- Zero-cost async/await (Tokio) without GC pauses
- Memory safety without runtime overhead
- Single static binary (no runtime dependencies)
- Comparable ecosystem maturity for networking (tonic, hyper)

Go was considered but GC pauses at >100K events/sec are problematic. Node.js is unsuitable for CPU-intensive log parsing.

### ADR-002: Why custom DSL over pure Lua

While Lua is powerful, observability transforms are repetitive (parse JSON, extract field, add tag, route). A custom DSL (VRL-style) provides:
- Type safety at config validation time
- Built-in functions for common ops (parse_json, parse_timestamp, ip_to_geo)
- Better error messages with line numbers
- Sandboxing (no file system access, no network calls)

Lua is available as escape hatch for complex logic.

### ADR-003: Why disk buffer with WAL over pure memory

At high throughput, memory alone is insufficient during output outages. Disk buffer with WAL:
- Survives process crashes (replay WAL on startup)
- Bounded memory usage regardless of backlog
- CRC32 verification detects disk corruption
- Separate fast (SSD) and slow (HDD) tier support

## Data Model (Internal Event)

```rust
struct Event {
    metadata: Metadata,       // source, timestamp, ingestion_time
    body: EventBody,          // LogRecord | Metric | Trace
    attributes: HashMap<String, Value>,
}

struct Metadata {
    source: String,           // "otlp", "syslog", "file"
    timestamp: DateTime<Utc>,
    ingestion_latency_ms: u64,
    partition_key: String,    // for consistent routing
}
```

## Pipeline Config Example

```yaml
sources:
  otlp_logs:
    type: otlp
    address: 0.0.0.0:4317
  
  syslog:
    type: syslog
    address: 0.0.0.0:514
    mode: udp

transforms:
  parse_json:
    type: remap
    inputs: ["syslog"]
    source: |
      . = parse_json!(.message)
      .timestamp = parse_timestamp!(.ts, "%Y-%m-%d %H:%M:%S")
      .env = get_env_var!("DEPLOY_ENV")
  
  filter_errors:
    type: filter
    inputs: ["parse_json"]
    condition: .level == "ERROR"

  sample_traces:
    type: sample
    inputs: ["otlp_logs"]
    rate: 10                  # 1 in 10

sinks:
  elasticsearch:
    type: elasticsearch
    inputs: ["filter_errors"]
    endpoint: http://es:9200
    index: logs-%Y.%m.%d
    
  s3_archive:
    type: s3
    inputs: ["parse_json"]
    bucket: obsflow-archive
    prefix: logs/
    compression: gzip
    
  prometheus_metrics:
    type: prometheus_remote_write
    inputs: ["sample_traces"]
    endpoint: http://prom:9090/api/v1/write
```

## Risks & Mitigation

1. **DSL Performance**: Native Rust functions for hot paths; Lua only for complex transforms. Pre-compiled AST caching.
2. **Backpressure Cascading**: Implement circuit breakers per output; shed load at input layer when all buffers full.
3. **Config Errors**: JSON Schema validation at load time; dry-run mode that validates without sending data.

## Roadmap

### Phase 1 (MVP) — Weeks 1-4
- Core pipeline engine (Rust + Tokio)
- 2 inputs: OTLP (gRPC), File tail
- 2 outputs: Elasticsearch, Stdout
- Basic transform DSL (filter, remap)
- Disk buffer with WAL
- CLI tool with config validation

### Phase 2 — Weeks 5-8
- Additional inputs: Syslog, HTTP JSON, Kafka
- Additional outputs: S3, Prometheus, Datadog, Kafka
- Lua transform support
- Sampling (head-based)
- Metrics aggregation
- Docker image + Helm chart

### Phase 3 — Weeks 9-12
- Control plane HTTP API
- Hot config reload
- Tail-based sampling
- Pipeline topology visualization
- Performance benchmarks and optimization
- OpenTelemetry ecosystem integration (collector replacement)

## Funding Appeal

The observability market exceeds $20B and is growing 12% annually. Every company using multiple observability tools needs a pipeline to route data. Currently, Cribl ($4B valuation) and Splunk dominate this niche with proprietary solutions. An open-source, vendor-neutral alternative aligns perfectly with the cloud-native ecosystem (CNCF, OpenTelemetry) and attracts sponsors from the entire observability toolchain.

Target sponsors: CNCF (Sandbox → Incubation path), Grafana Labs, Datadog (integration partner), AWS/GCP/Azure (marketplace), VC firms specializing in devtools (Heavybit, Unusual Ventures).
