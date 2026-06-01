use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Instant;

use axum::{
    extract::State,
    response::IntoResponse,
    routing::get,
    Router,
};

#[derive(Clone)]
pub struct Metrics {
    events_processed: Arc<AtomicU64>,
    events_errored: Arc<AtomicU64>,
    start_time: Instant,
}

impl Metrics {
    pub fn new() -> Self {
        Self {
            events_processed: Arc::new(AtomicU64::new(0)),
            events_errored: Arc::new(AtomicU64::new(0)),
            start_time: Instant::now(),
        }
    }

    pub fn increment_processed(&self) {
        self.events_processed.fetch_add(1, Ordering::Relaxed);
    }

    pub fn increment_errored(&self) {
        self.events_errored.fetch_add(1, Ordering::Relaxed);
    }

    pub fn events_processed(&self) -> u64 {
        self.events_processed.load(Ordering::Relaxed)
    }

    pub fn events_errored(&self) -> u64 {
        self.events_errored.load(Ordering::Relaxed)
    }

    pub fn uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

pub async fn start_metrics_server(port: u16, metrics: Metrics) -> anyhow::Result<()> {
    let app = Router::new()
        .route("/metrics", get(metrics_handler))
        .with_state(metrics);

    let addr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|e| anyhow::anyhow!("Failed to bind metrics server to {}: {}", addr, e))?;

    tracing::info!("Metrics server listening on http://{}/metrics", addr);

    axum::serve(listener, app)
        .await
        .map_err(|e| anyhow::anyhow!("Metrics server error: {}", e))?;

    Ok(())
}

async fn metrics_handler(State(metrics): State<Metrics>) -> impl IntoResponse {
    let processed = metrics.events_processed();
    let errored = metrics.events_errored();
    let uptime = metrics.uptime_seconds();

    format!(
        "# HELP obsflow_events_processed_total Total number of events processed\n\
         # TYPE obsflow_events_processed_total counter\n\
         obsflow_events_processed_total {}\n\
         # HELP obsflow_events_errored_total Total number of events that encountered errors\n\
         # TYPE obsflow_events_errored_total counter\n\
         obsflow_events_errored_total {}\n\
         # HELP obsflow_uptime_seconds Total uptime in seconds\n\
         # TYPE obsflow_uptime_seconds gauge\n\
         obsflow_uptime_seconds {}\n",
        processed, errored, uptime
    )
}
