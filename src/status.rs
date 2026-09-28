use dashmap::DashMap;
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

pub type StatusStore = Arc<DashMap<Uuid, TicketStatus>>;

#[derive(Serialize, Clone, Copy, Debug)]
#[serde(rename_all = "snake_case")]
pub enum TicketStatus {
    Searching,
    Matched,
    Cancelled,
    Expired,
}

pub fn set_status(store: &StatusStore, ticket_id: Uuid, status: TicketStatus) {
    store.as_ref().insert(ticket_id, status);
}

pub fn get_status(store: &StatusStore, ticket_id: Uuid) -> Option<TicketStatus> {
    store.as_ref().get(&ticket_id).map(|r| *r)
}

pub fn remove_status(store: &StatusStore, ticket_id: Uuid) -> Option<TicketStatus> {
    store.as_ref().remove(&ticket_id).map(|(_, status)| status)
}
