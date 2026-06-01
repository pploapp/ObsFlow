use async_trait::async_trait;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::sync::watch;

use anyhow::{Context, Result};
use axum::{
    extract::State,
    http::StatusCode,
    response::IntoResponse,
    routing::post,
    Json, Router,
};
use chrono::Utc;
use serde_json::Value;

use crate::buffer::EventSender;
use crate::event::Event;
use crate::inputs::Input;

pub struct HttpInput {
    pub address: String,
    pub source_name: String,
}

struct AppState {
    sender: EventSender,
    source_name: String,
}

#[async_trait]
impl Input for HttpInput {
    async fn run(
        &self,
        sender: EventSender,
        mut shutdown: watch::Receiver<bool>,
    ) -> Result<()> {
        let addr: SocketAddr = self
            .address
            .parse()
            .with_context(|| format!("Invalid HTTP input address: {}", self.address))?;

        let state = Arc::new(AppState {
            sender,
            source_name: self.source_name.clone(),
        });

        let app = Router::new()
            .route("/events", post(receive_event))
            .with_state(state);

        let listener = tokio::net::TcpListener::bind(addr)
            .await
            .with_context(|| format!("Failed to bind HTTP input to {}", addr))?;

        tracing::info!("HTTP input listening on {}", addr);

        let server = axum::serve(listener, app);

        tokio::select! {
            result = server => {
                result.context("HTTP input server error")?;
            }
            _ = shutdown.changed() => {
                if *shutdown.borrow() {
                    tracing::info!("Shutting down HTTP input");
                }
            }
        }

        Ok(())
    }
}

async fn receive_event(
    State(state): State<Arc<AppState>>,
    Json(body): Json<Value>,
) -> impl IntoResponse {
    let event = Event {
        timestamp: Utc::now(),
        source: state.source_name.clone(),
        body,
        metadata: HashMap::new(),
    };

    if state.sender.send(event).await.is_err() {
        tracing::debug!("Channel closed, dropping HTTP event");
        return StatusCode::SERVICE_UNAVAILABLE;
    }

    StatusCode::ACCEPTED
}
