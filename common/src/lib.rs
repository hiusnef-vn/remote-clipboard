use std::net::IpAddr;

use getset_macro::GetSet;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, GetSet)]
pub struct ClipboardMessage {
    id: Uuid,
    content: String,
}

#[derive(Serialize, Deserialize, Debug, Clone, GetSet)]
pub struct Peer {
    id: Uuid,
    name: String,
    address: IpAddr,
    port: u16,
}

#[derive(Serialize, Deserialize, Debug, Clone, GetSet)]
pub struct Config {
    listen: String,
    peers: Vec<String>,
    control_port: u16,
    cert_path: String,
    key_path: String,
}
