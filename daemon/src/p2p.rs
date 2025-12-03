use anyhow::Result;
use common::Config;

pub async fn run_p2p(_config: Config) -> Result<()> {
    println!("P2P QUIC node started (skeleton)");

    // TODO: setup quinn server/client, fanout partial mesh

    Ok(())
}
