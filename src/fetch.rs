use anyhow::{anyhow, Context, Result};
use reqwest::Client;
use url::Url;

pub async fn fetch_directory(client: &Client, url: &Url) -> Result<String> {
    let response = client
        .get(url.as_str())
        .send()
        .await
        .context("Failed to send GET request")?;

    let status = response.status();
    if !status.is_success() {
        return Err(anyhow!("HTTP error: {}", status));
    }

    let html = response
        .text()
        .await
        .context("Failed to read response body")?;

    Ok(html)
}
