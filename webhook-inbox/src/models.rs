use axum::body::Bytes;
use axum::http::{HeaderMap, Method};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use chrono::{DateTime, Utc};
use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};
use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use uuid::Uuid;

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
    /// Raw bytes, exactly as received. See [`serialize_body`] for the JSON form.
    #[serde(serialize_with = "serialize_body")]
    pub body: Vec<u8>,
    pub timestamp: DateTime<Utc>,
}

impl CapturedRequest {
    pub fn new(method: &Method, query: Option<String>, headers: &HeaderMap, body: &Bytes) -> Self {
        let headers: Vec<(String, String)> = headers
            .iter()
            .map(|(key, value)| {
                (
                    key.to_string(),
                    String::from_utf8_lossy(value.as_bytes()).into_owned(),
                )
            })
            .collect();

        Self {
            method: method.to_string(),
            query,
            headers,
            body: body.to_vec(),
            timestamp: Utc::now(),
        }
    }
}

/// Writes the body as `{"encoding": "utf8", "data": "<text>"}` when the bytes
/// are valid UTF-8, and as `{"encoding": "base64", "data": "<base64>"}` otherwise,
/// so binary bodies survive the trip through JSON without losing data.
fn serialize_body<S: Serializer>(body: &[u8], serializer: S) -> Result<S::Ok, S::Error> {
    let mut out = serializer.serialize_struct("Body", 2)?;
    match std::str::from_utf8(body) {
        Ok(text) => {
            out.serialize_field("encoding", "utf8")?;
            out.serialize_field("data", text)?;
        }
        Err(_) => {
            out.serialize_field("encoding", "base64")?;
            out.serialize_field("data", &BASE64.encode(body))?;
        }
    }
    out.end()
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
