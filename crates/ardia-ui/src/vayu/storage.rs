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
    load_scratchpad_at(&data_root())
}

pub fn save_scratchpad(text: &str) {
    let _ = save_scratchpad_at(&data_root(), text);
}

pub fn parse_dotenv(contents: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for raw_line in contents.lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let stripped = line.strip_prefix("export ").unwrap_or(line).trim();
        let Some((key, value)) = stripped.split_once('=') else {
            continue;
        };
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        let val = value.trim();
        let unquoted = if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
            || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
        {
            &val[1..val.len() - 1]
        } else {
            val
        };
        if !unquoted.is_empty() {
            map.insert(key.to_owned(), unquoted.to_owned());
        }
    }
    map
}

pub fn save_env_entry_at(path: &Path, key: &str, value: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut map = fs::read_to_string(path)
        .map(|raw| parse_dotenv(&raw))
        .unwrap_or_default();
    map.insert(key.trim().to_owned(), value.trim().to_owned());
    let mut keys: Vec<String> = map.keys().cloned().collect();
    keys.sort();
    let mut lines = String::new();
    for k in keys {
        if let Some(v) = map.get(&k) {
            lines.push_str(&format!("{k}={v}\n"));
        }
    }
    fs::write(path, lines)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
    }
    Ok(())
}

pub fn save_gemini_key(api_key: &str) -> std::io::Result<()> {
    save_env_entry_at(&config_env_path(), "GEMINI_API_KEY", api_key)
}

pub fn save_local_endpoint(url: &str) -> std::io::Result<()> {
    save_env_entry_at(&config_env_path(), "VAYU_AI_BASE_URL", url)
}

pub fn load_ai_config() -> VayuAiConfig {
    let mut env_map = HashMap::new();
    let mut candidates = vec![config_env_path(), data_root().join(".env")];
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join(".env"));
    }
    if let Ok(home) = std::env::var("HOME") {
        candidates.push(PathBuf::from(home).join(".vayu.env"));
    }
    for path in candidates {
        if let Ok(raw) = fs::read_to_string(path) {
            for (k, v) in parse_dotenv(&raw) {
                env_map.entry(k).or_insert(v);
            }
        }
    }
    let pick = |name: &str| {
        std::env::var(name)
            .ok()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| env_map.get(name).cloned())
    };
    VayuAiConfig {
        gemini_api_key: pick("GEMINI_API_KEY"),
        openai_api_key: pick("OPENAI_API_KEY"),
        base_url: pick("VAYU_AI_BASE_URL"),
        model: pick("VAYU_AI_MODEL"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratchpad_persists_round_trip() {
        let dir = std::env::temp_dir().join(format!(
            "vayu-scratchpad-test-{}",
            ardia_state::store::now_ms()
        ));
        save_scratchpad_at(&dir, "Ship Vayu Liquid Glass").expect("save");
        let loaded = load_scratchpad_at(&dir);
        assert_eq!(loaded.text, "Ship Vayu Liquid Glass");
        assert!(loaded.updated_at > 0);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dotenv_parser_reads_quoted_and_exported_keys() {
        let parsed = parse_dotenv(
            "GEMINI_API_KEY=\"test-key-123\"\nexport VAYU_AI_MODEL='gemini-2.5-flash'\nEMPTY=\n",
        );
        assert_eq!(
            parsed.get("GEMINI_API_KEY").map(String::as_str),
            Some("test-key-123")
        );
        assert_eq!(
            parsed.get("VAYU_AI_MODEL").map(String::as_str),
            Some("gemini-2.5-flash")
        );
        assert!(!parsed.contains_key("EMPTY"));
    }
}
