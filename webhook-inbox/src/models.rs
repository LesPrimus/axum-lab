use serde::Serialize;
use std::collections::HashMap;
use std::sync::RwLock;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
pub struct Bin {
    pub id: Uuid,
}

impl Bin {
    pub fn new() -> Self {
        Self { id: Uuid::new_v4() }
    }
}

#[derive(Debug)]
pub struct AppState {
    pub bins: RwLock<HashMap<Uuid, Bin>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            bins: RwLock::new(HashMap::new()),
        }
    }
}
