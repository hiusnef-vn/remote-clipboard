use std::collections::HashSet;

use common::Config;
use getset_macro::GetSet;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, GetSet)]
pub struct AppContext {
    config_path: Config,
    clipboard_history: HashSet<String>,
}
