use crate::models::{Ticket, TicketRequest};
use crate::queue;
use crate::queue::TicketQueue;
use crate::status;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::{delete, get, post},
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use uuid::Uuid;

//Struct Ticket
#[derive(Clone)]
pub struct AppState {
    pub queue: TicketQueue,
    pub status_store: status::StatusStore,
}

#[derive(Deserialize)]
pub struct DeleteQuery {
    pub region: String,
}

// Struct JSON (Use it later *mybe :b)
//#[derive(Serialize)]
//pub struct StatusResponse {
//    ticket_id: Uuid,
//     status: status::TicketStatus,
// }

// #[derive(Serialize)]
// struct ErrorResponse {
//     error: String,
// }

async fn submit_ticket(
    State(state): State<Arc<AppState>>,
    Json(tic): Json<TicketRequest>,
) -> impl IntoResponse {
    let ticket = Ticket::from_request(tic);
    queue::add_ticket(&state.queue, ticket.clone());
    status::set_status(
        &state.status_store,
        ticket.id,
        status::TicketStatus::Searching,
    );
    (StatusCode::CREATED, Json(ticket))
}

async fn cancel_ticket(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(delete): Query<DeleteQuery>,
) -> impl IntoResponse {
    if queue::remove_ticket(&state.queue, &delete.region, id) {
        status::set_status(&state.status_store, id, status::TicketStatus::Cancelled);
        (
            StatusCode::OK,
            Json(serde_json::json!({"status": "cancelled"})),
        )
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "ticket not found"})),
        )
    }
}

async fn ticket_status(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
) -> impl IntoResponse {
    if let Some(status) = status::get_status(&state.status_store, id) {
        (
            StatusCode::OK,
            Json(serde_json::json!({
                "ticket_id": id,
                "status": status,
            })),
        )
    } else {
        (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({
                "error": "ticket not found",
            })),
        )
    }
}

async fn health() -> impl IntoResponse {
    (StatusCode::OK, Json(serde_json::json!({"status": "OK"})))
}

pub fn build_router(state: Arc<AppState>) -> axum::Router {
    Router::new()
        .route("/health", get(health))
        .route("/tickets", post(submit_ticket))
        .route("/tickets/{id}/status", get(ticket_status))
        .route("/tickets/{id}", delete(cancel_ticket))
        .with_state(state)
}
