mod clipboard;
mod context;
mod daemon;
mod ipc;
mod p2p;

use anyhow::Result;
use common::Config;
use daemon::run;
use std::{env, sync::Arc};

use crate::context::AppContext;

#[tokio::main]
async fn main() -> Result<()> {
    // let context: AppContext = AppContext::new();

    let config_path = env::args().nth(1).unwrap_or("config.json".to_string());
    let config_str = std::fs::read_to_string(&config_path)?;
    let config: Config = serde_json::from_str(&config_str)?;

    // Khởi chạy daemon
    run(Arc::new(config)).await
}
