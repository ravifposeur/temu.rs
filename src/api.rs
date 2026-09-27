use::crate::queue::TicketQueue;
use std::sync::Arc;

#[derive(Clone)]
pub struct AppState {
    pub queue: TicketQueue,
}

fn async submit_ticket(State(state): State<AppState>, Json(tic): Json<TicketRequest>) -> impl IntoResponse {
    let ticket = Ticket::from_request(tic);
    queue::add_ticket(state, ticket.clone());
    Ok((StatusCode::CREATED, Json(ticket)))
}

fn async main() -> {

}
