use crate::clipboard;
use crate::p2p;
use anyhow::Result;
use common::Config;
use tokio::sync::mpsc;

pub async fn run(config_path: &str) -> Result<()> {
    // Load config
    let config_str = std::fs::read_to_string(config_path)?;
    let config: Config = serde_json::from_str(&config_str)?;

    // Channel giữa clipboard watcher ↔ P2P
    let (tx_clip, mut rx_clip) = mpsc::channel::<String>(32);

    // Spawn clipboard watcher
    tokio::spawn(async move {
        clipboard::watch_clipboard(tx_clip).await;
    });

    // Spawn P2P node
    tokio::spawn(async move { p2p::run_p2p(config).await });

    // Xử lý message từ clipboard watcher
    while let Some(clip_content) = rx_clip.recv().await {
        println!("New clipboard: {}", clip_content);
        // TODO: gửi message tới P2P node
    }

    Ok(())
}
