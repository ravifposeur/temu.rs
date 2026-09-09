pub type TicketQueue = Arc<DashMap<String, Vec<Ticket>>>;

pub fn add_ticket(queue: TicketQueue, ticket: Ticket) -> () {
    let region = ticket.region.clone();
    (*queue).entry(region).or_insert_with(Vec::new).push(ticket);
}

pub fn remove_ticket(queue: TicketQueue, region: &str, id: Uuid) -> bool {}

pub fn get_ticket_by_region(queue: TicketQueue, region: &str) -> Vec<Ticket> {}

pub fn pop_matched_ticket(queue: &TicketQueue, region: &str, ids: &[Uuid]) -> Vec<Ticket> {}

pub fn get_all_ticket(queue: &TicketQueue) -> Vec<(String, Vec<Ticket>)> {}
