use crate::api::AppState;
use crate::models::Ticket;
use crate::status::TicketStatus;

use dashmap::DashMap;
use std::sync::Arc;
use uuid::Uuid;

mod api;
mod models;
mod queue;
mod status;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();
    let ticket_queue: Arc<DashMap<String, Vec<Ticket>>> = Arc::new(DashMap::new());
    let status_store: Arc<DashMap<Uuid, TicketStatus>> = Arc::new(DashMap::new());
    let app_state: Arc<AppState> = Arc::new(AppState {
        queue: ticket_queue,
        status_store,
    });
    let app = api::build_router(app_state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("Temu Matchmaking runing on {}", "http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
