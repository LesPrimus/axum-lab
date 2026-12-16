use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
pub struct Bin {
    pub id: Uuid,
}

impl Default for Bin {
    fn default() -> Self {
        Self::new()
    }
}

impl Bin {
    pub fn new() -> Self {
        Self { id: Uuid::new_v4() }
    }
}

#[derive(Debug, Default, Clone)]
pub struct AppState {
    pub bins: Arc<RwLock<HashMap<Uuid, Bin>>>,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            bins: Arc::new(RwLock::new(HashMap::new())),
        }
    }
}
