use reqwest::header::AUTHORIZATION;
use reqwest::{Method, Url};
use serde::de::DeserializeOwned;
use sqlx_playground::models::Project;
use std::fmt;

struct Client {
    http_client: reqwest::Client,
    base_url: Url,
    api_key: String,
}

// Written by hand instead of derived, so the API key never ends up in logs.
impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("http_client", &self.http_client)
            .field("base_url", &self.base_url.as_str())
            .field("api_key", &"[redacted]")
            .finish()
    }
}

impl Client {
    pub fn new(
        http_client: reqwest::Client,
        base_url: &str,
        api_key: impl Into<String>,
    ) -> anyhow::Result<Self> {
        let mut base_url = Url::parse(base_url)?;
        // `join` replaces the last segment of the base unless it ends in '/'.
        if !base_url.path().ends_with('/') {
            base_url.set_path(&format!("{}/", base_url.path()));
        }
        Ok(Self {
            http_client,
            base_url,
            api_key: api_key.into(),
        })
    }

    pub fn build_url(&self, path: &str) -> anyhow::Result<Url> {
        // A leading '/' would make `join` discard the base path entirely.
        let url = self.base_url.join(path.trim_start_matches('/'))?;
        Ok(url)
    }

    async fn request<T: DeserializeOwned>(
        &self,
        method: Method,
        url: &str,
    ) -> anyhow::Result<T> {
        let result = self
            .http_client
            .request(method, self.build_url(url)?)
            .header(AUTHORIZATION, format!("MnSK {}", self.api_key))
            .send()
            .await?
            .error_for_status()?
            .json::<T>()
            .await?;

        Ok(result)
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();

    let base_url = std::env::var("REMOTE_URL")?;
    let api_key = std::env::var("UAK")?;
    let http_client = reqwest::Client::new();

    let client = Client::new(http_client, &base_url, api_key)?;
    let response: Vec<Project> = client
        .request(Method::GET, "api/core/projects")
        .await?;
    dbg!(response);
    Ok(())
}
