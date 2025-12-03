mod clipboard;
mod daemon;
mod ipc;
mod p2p;

use anyhow::Result;
use daemon::run;
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    // Lấy đường dẫn config từ CLI hoặc dùng mặc định
    let config_path = env::args().nth(1).unwrap_or("config.json".to_string());
    println!("Starting daemon with config: {}", config_path);

    // Khởi chạy daemon
    run(&config_path).await
}
