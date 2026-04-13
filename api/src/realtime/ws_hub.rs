//! In-memory broadcast channels keyed by `match_id` (single API instance).

use std::collections::HashMap;
use std::sync::Arc;

use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

const ROOM_CAPACITY: usize = 256;

#[derive(Clone)]
pub struct WsHub {
    rooms: Arc<RwLock<HashMap<Uuid, broadcast::Sender<String>>>>,
}

impl WsHub {
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub async fn subscribe(&self, match_id: Uuid) -> broadcast::Receiver<String> {
        let mut guard = self.rooms.write().await;
        let tx = guard
            .entry(match_id)
            .or_insert_with(|| broadcast::channel(ROOM_CAPACITY).0);
        tx.subscribe()
    }

    pub async fn broadcast_text(&self, match_id: Uuid, payload: String) {
        let guard = self.rooms.read().await;
        if let Some(tx) = guard.get(&match_id) {
            let _ = tx.send(payload);
        }
    }
}

impl Default for WsHub {
    fn default() -> Self {
        Self::new()
    }
}
