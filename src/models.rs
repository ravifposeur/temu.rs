use serde::{Clone, Debug, Deserialize, Serialize};
use std::collections::HashMap;
use std::time;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Ticket {
    pub id: Uuid,
    pub player_id: String,
    pub region: String,
    pub game_mode: String,
    pub mmr: Option<i32>,
    pub party_id: Option<String>,
    pub latency: Option<i32>,
    pub custom_data: HashMap<String, serde_json::Value>,
    #[serde(skip_serializing)]
    created_at: time::Instant,
}

impl Ticket {
    pub fn new(player_id: String, region: String, game_mode: String) -> Self {
        Self {
            id: Uuid::new_v4(),
            player_id,
            region,
            game_mode,
            mmr: None,
            party_id: None,
            latency: None,
            custom_data: HashMap::new(),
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
