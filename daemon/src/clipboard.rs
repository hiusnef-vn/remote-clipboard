use arboard::Clipboard;
use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, sleep};

use crate::clipboard;

pub async fn watch_clipboard(tx: Sender<String>) {
    let mut last_clipboard = String::new();
    let mut last_image_hash = Vec::new();
    let mut clipboard = Clipboard::new().unwrap();

    loop {
        if let Ok(text) = clipboard.get_text()
            && text != last_clipboard
        {
            last_clipboard = text.clone();
            let _ = tx.send(text).await;
        }
        if let Ok(image) = clipboard.get_image() {
            let image_info = format!(
                "Image: {}x{}, {} bytes",
                image.width,
                image.height,
                image.bytes.len()
            );
            println!("Got image from clipboard: {}", image_info);
            let image_hash = image.bytes.iter().cloned().collect::<Vec<u8>>();
            if image_hash != last_image_hash.as_slice() {
                println!("New image detected in clipboard {:?}", image_hash);
                last_image_hash = image_hash.to_vec();
                let _ = tx.send(image_info).await;
            }
        }
        sleep(Duration::from_millis(500)).await;
    }
}
