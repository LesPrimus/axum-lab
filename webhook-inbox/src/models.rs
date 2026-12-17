use chrono::{DateTime, Utc};
use serde::Serialize;
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use axum::body::Bytes;
use axum::http::{HeaderMap, Method};
use uuid::{Uuid};

#[derive(Clone, Debug, Serialize)]
pub struct Bin {
    pub id: Uuid,
    pub requests: Vec<CapturedRequest>,
}

impl Default for Bin {
    fn default() -> Self {
        Self::new()
    }
}

impl Bin {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4(),
            requests: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct CapturedRequest {
    pub method: String,
    pub query: Option<String>,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub timestamp: DateTime<Utc>,
}

impl CapturedRequest {
    pub fn new(
        method: &Method,
        query: Option<String>,
        headers: &HeaderMap,
        body: &Bytes,
    ) -> Self {
        
        let headers: Vec<(String, String)> = headers
            .iter()
            .map(|(key, value)| {
                (key.to_string(), String::from_utf8_lossy(value.as_bytes()).into_owned())
            }).collect();

        Self {
            method: method.to_string(),
            query,
            headers,
            body: body.to_vec(),
            timestamp: Utc::now(),
        }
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
