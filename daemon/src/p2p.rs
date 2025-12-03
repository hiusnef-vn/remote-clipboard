use std::sync::Arc;

use anyhow::Result;
use common::Config;

pub async fn run_p2p(_config: Arc<Config>) -> Result<()> {
    println!("P2P QUIC node started {:?}", _config);

    // todo!("Implement P2P functionality");
    Ok(())
}
