use crate::models::Ticket;
use dashmap::DashMap;
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

pub type TicketQueue = Arc<DashMap<String, Vec<Ticket>>>;

pub fn add_ticket(queue: &TicketQueue, ticket: Ticket) -> () {
    let region = ticket.region.clone();
    (*queue).entry(region).or_insert_with(Vec::new).push(ticket);
}

pub fn remove_ticket(queue: &TicketQueue, region: &str, id: Uuid) -> bool {
    if let Some(mut vec) = (*queue).get_mut(region) {
        let before_len = vec.len();
        vec.retain(|t| t.id != id);
        let after_len = vec.len();
        return before_len != after_len;
    }
    false
}

pub fn get_ticket_by_region(queue: &TicketQueue, region: &str) -> Vec<Ticket> {
    (*queue)
        .get(region)
        .map(|v| v.clone())
        .unwrap_or_else(Vec::new)
}

pub fn pop_matched_tickets(queue: &TicketQueue, region: &str, ids: &[Uuid]) -> Vec<Ticket> {
    if let Some(mut entry) = (*queue).get_mut(region) {
        let mut matched = Vec::new();
        let mut remaining = Vec::new();
        for ticket in entry.iter() {
            if ids.contains(&ticket.id) {
                matched.push(ticket.clone());
            } else {
                remaining.push(ticket.clone());
            }
        }
        *entry = remaining;
        matched
    } else {
        Vec::new()
    }
}

pub fn get_all_tickets(queue: &TicketQueue) -> Vec<(String, Vec<Ticket>)> {
    let mut result = Vec::new();
    for entry in (*queue).iter() {
        let region = entry.key().clone();
        let tickets = entry.value().clone();
        result.push((region, tickets));
    }
    result
}
