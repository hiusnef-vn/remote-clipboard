use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct ClipboardMessage {
    pub id: Uuid,
    pub content: String,
    pub ttl: u8,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Config {
    pub listen: String,     // address:port
    pub peers: Vec<String>, // list peer addresses
    pub fanout: usize,      // số lượng peer gửi clipboard
    pub control_port: u16,  // IPC port để GUI/CLI connect
    pub ttl: u8,            // TTL message
    pub cert_path: String,
    pub key_path: String,
}
