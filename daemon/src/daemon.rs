use std::sync::Arc;

use crate::clipboard;
use crate::p2p;
use anyhow::Result;
use common::Config;
use tokio::sync::mpsc;

pub async fn run(config: Arc<Config>) -> Result<()> {
    // Channel for clipboard updates
    // tx_clip: Sender for clipboard updates
    // rx_clip: Receiver for processing them
    let (tx_clip, mut rx_clip) = mpsc::channel::<String>(32);

    // Run clipboard watcher
    tokio::spawn(async move {
        println!("Starting clipboard watcher...");
        clipboard::watch_clipboard(tx_clip).await;
    });

    // Run P2P node
    tokio::spawn(async move {
        println!("Starting P2P connection...");
        p2p::run_p2p(config).await
    });

    // Handle messages from clipboard watcher
    // Wait for new clipboard content from rx_clip then process it
    while let Some(clip_content) = rx_clip.recv().await {
        println!("New clipboard: {}", clip_content);
        // todo!("Broadcast clipboard to peers via P2P");
    }

    Ok(())
}
