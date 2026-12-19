use rebuilderd_common::errors::*;
use rebuilderd_common::http;
use std::fs;

pub mod alpine;
pub mod archlinux;
pub mod debian;
pub mod fedora;
pub mod openwrt;
pub mod repomd;
pub mod tails;

pub async fn fetch_url_or_path(client: &http::Client, path: &str) -> Result<Option<Vec<u8>>> {
    // If it doesn't look like a url, read from disk
    if !path.starts_with("https://") && !path.starts_with("http://") {
        info!("Reading {:?}...", path);
        let bytes = fs::read(path).context(format!("Failed to open file: {path:?}"))?;
        return Ok(Some(bytes));
    }

    info!("Downloading {:?}...", path);
    let response = client.get(path).send().await?;

    if response.status() == http::StatusCode::NOT_FOUND {
        return Ok(None);
    }

    let bytes = response.error_for_status()?.bytes().await?.to_vec();

    Ok(Some(bytes))
}

pub trait Pkg {
    fn binary_pkg_name(&self) -> &str;

    fn source_pkg_name(&self) -> Option<&str>;

    fn maintainers(&self) -> Box<dyn Iterator<Item = &str> + '_>;
}
