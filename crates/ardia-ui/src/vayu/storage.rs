use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScratchpadData {
    pub text: String,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VayuAiConfig {
    pub gemini_api_key: Option<String>,
    pub openai_api_key: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
}

impl VayuAiConfig {
    pub fn has_provider(&self) -> bool {
        self.gemini_api_key.is_some()
            || self.openai_api_key.is_some()
            || self.base_url.is_some()
    }
}

pub fn data_root() -> PathBuf {
    if let Ok(dir) = std::env::var("ARDIA_DATA_DIR")
        && !dir.trim().is_empty()
    {
        return PathBuf::from(dir);
    }
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("Vayu");
    }
    std::env::temp_dir().join("vayu-data")
}

pub fn config_env_path() -> PathBuf {
    if let Ok(home) = std::env::var("HOME") {
        return PathBuf::from(home).join(".config").join("vayu").join(".env");
    }
    data_root().join(".env")
}

pub fn scratchpad_path(root: &Path) -> PathBuf {
    root.join("vayu_scratchpad.json")
}

pub fn load_scratchpad_at(root: &Path) -> ScratchpadData {
    let path = scratchpad_path(root);
    let Ok(raw) = fs::read_to_string(path) else {
        return ScratchpadData::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_scratchpad_at(root: &Path, text: &str) -> std::io::Result<()> {
    fs::create_dir_all(root)?;
    let data = ScratchpadData {
        text: text.to_owned(),
        updated_at: ardia_state::store::now_ms(),
    };
    let json = serde_json::to_string_pretty(&data)
        .map_err(|err| std::io::Error::new(std::io::ErrorKind::InvalidData, err))?;
    fs::write(scratchpad_path(root), json)
}

pub fn load_scratchpad() -> ScratchpadData {
