use std::{cmp::min, path::PathBuf};
use futures_util::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use tokio::io::AsyncWriteExt;

pub async fn download(client: &Client, url: &str, path: &PathBuf) -> Result<(), String> {
    let res = client
        .get(url)
        .send()
        .await
        .map_err(|_| format!("Failed to GET from '{}'", url))?;

    let total_size = res
        .content_length()
        .ok_or_else(|| format!("Failed to get content length from '{}'", url))?;

    let pb = ProgressBar::new(total_size);
    let style = ProgressStyle::default_bar()
        .template("{msg}\n{spinner:.green} [{elapsed_precise}] [{wide_bar}] {bytes}/{total_bytes} ({bytes_per_sec}, {eta})")
        .map_err(|_| "Invalid progress bar style!".to_string())?
        .progress_chars("#>-");

    pb.set_style(style);
    pb.set_message(format!("Downloading {}", url));

    let mut file = tokio::fs::File::create(path)
        .await
        .map_err(|_| format!("Failed to create file '{:#?}'", path))?;

    let mut downloaded: u64 = 0;
    let mut stream = res.bytes_stream();

    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|_| "Error while downloading file".to_string())?;
        file.write_all(&chunk)
            .await
            .map_err(|_| "Error while writing to file".to_string())?;
        downloaded = min(downloaded + chunk.len() as u64, total_size);
        pb.set_position(downloaded);
    }

    pb.finish_with_message(format!("Downloaded {} to {}", url, path.display()));
    Ok(())
}
