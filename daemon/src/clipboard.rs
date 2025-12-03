use arboard::Clipboard;
use tokio::sync::mpsc::Sender;
use tokio::time::{Duration, sleep};

pub async fn watch_clipboard(tx: Sender<String>) {
    let mut last_clipboard = String::new();
    let mut clipboard = Clipboard::new().unwrap();

    loop {
        if let Ok(text) = clipboard.get_text() {
            if text != last_clipboard {
                last_clipboard = text.clone();
                let _ = tx.send(text).await;
            }
        }
        sleep(Duration::from_millis(500)).await;
    }
}
