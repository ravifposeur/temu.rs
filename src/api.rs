use crate::queue::TicketQueue;
use axum::extract::{Path, Query, State};
use serde::Deserialize;
use std::sync::Arc;
use uuid::Uuid;

#[derive(Clone)]
pub struct AppState {
    pub queue: TicketQueue,
}
#[derive(Deserialize)]
pub struct DeleteQuery {
    pub region: String,
}

async fn submit_ticket(
    State(state): State<Arc<AppState>>,
    Json(tic): Json<TicketRequest>,
) -> impl IntoResponse {
    let ticket = Ticket::from_request(tic);
    queue::add_ticket(&state.queue, ticket.clone());
    (StatusCode::CREATED, Json(ticket))
}

async fn delete_ticket(
    State(state): State<Arc<AppState>>,
    Path(id): Path<Uuid>,
    Query(delete): Query<DeleteQuery>,
) -> impl IntoResponse {
    if queue::remove_ticket(&state.queue, &delete.region, id) {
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
