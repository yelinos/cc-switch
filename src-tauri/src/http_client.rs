//! Shared outbound HTTP client for Pi Switch integrations.
use once_cell::sync::Lazy;
use reqwest::Client;
use std::time::Duration;

static CLIENT: Lazy<Client> = Lazy::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(600))
        .connect_timeout(Duration::from_secs(30))
        .pool_max_idle_per_host(10)
        .user_agent("pi-switch/0.1")
        .build()
        .unwrap_or_default()
});

pub fn get() -> Client {
    CLIENT.clone()
}
