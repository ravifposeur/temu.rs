use serde::{Clone, Debug, Deserialize, Serialize};
use std::collections::HashMap;
use std::time;
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct TicketRequest {
    pub player_id: String,
    pub region: String,
    pub game_mode: String,
    #[serde(default)]
    pub mmr: Option<i32>,
    #[serde(default)]
    pub party_id: Option<String>,
    #[serde(default)]
    pub latency: Option<i32>,
    #[serde(default)]
    pub custom_data: HashMap<String, serde_json::Value>,
}

#[derive(Serialize, Debug, Clone)]
pub struct Ticket {
    pub id: Uuid,
    pub player_id: String,
    pub region: String,
    pub game_mode: String,
    pub mmr: Option<i32>,
    pub party_id: Option<String>,
    pub latency: Option<i32>,
    pub custom_data: HashMap<String, serde_json::Value>,
    #[serde(skip)]
    created_at: time::Instant,
}

impl Ticket {
    pub fn from_request(req: TicketRequest) -> Self {
        Self {
            id: Uuid::new_v4(),
            player_id: req.player_id,
            region: req.region,
            game_mode: req.game_mode,
            mmr: req.mmr,
            party_id: req.party_id,
            latency: req.latency,
            custom_data: req.custom_data,
            created_at: time::Instant::now(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct MatchResult {
    pub match_id: String,
    pub tickets: Vec<Ticket>,
    pub region: String,
}

fn main() {}
