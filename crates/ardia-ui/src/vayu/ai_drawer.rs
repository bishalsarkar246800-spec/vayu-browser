use std::process::Command;
use std::sync::{Arc, OnceLock};

use ardia_theme::vayu::{
    DEEP_PINE_TEAL, IMPASTO_INK, IMPASTO_MUTED, OBSIDIAN_INK, OBSIDIAN_MUTED, OCHRE_GOLD,
    SAGE_OLIVE,
};
use gpui::{
    AnyElement, ClipboardItem, FontWeight, IntoElement, ParentElement, SharedString, Styled, div,
    prelude::*,
};
use parking_lot::Mutex;

use crate::primitives::glass::vayu_liquid_glass_panel;
use crate::primitives::text_input::TextInput;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::vayu::storage::{VayuAiConfig, load_ai_config, save_gemini_key, save_local_endpoint};
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub const DRAWER_WIDTH: f32 = 348.0;
pub const DRAWER_MARGIN: f32 = 12.0;

#[derive(Clone, Debug)]
pub enum AiEntry {
    Section {
        heading: String,
        body: Option<String>,
    },
    FollowUp {
        question: String,
        answer: Option<String>,
    },
}

#[derive(Default)]
struct DrawerState {
    open: bool,
    busy: bool,
    setup_open: bool,
    setup_dismissed: bool,
    entries: Vec<AiEntry>,
}

fn shared_state() -> &'static Arc<Mutex<DrawerState>> {
    static STATE: OnceLock<Arc<Mutex<DrawerState>>> = OnceLock::new();
    STATE.get_or_init(|| Arc::new(Mutex::new(DrawerState::default())))
}

pub fn is_open() -> bool {
    shared_state().lock().open
}

pub fn toggle_global() {
    let mut guard = shared_state().lock();
    guard.open = !guard.open;
}

pub fn close_global() {
    shared_state().lock().open = false;
}

fn submit_request(
    entry: AiEntry,
    prompt: String,
    page_title: String,
    page_url: String,
    page_excerpt: String,
) {
    let state = Arc::clone(shared_state());
    let cfg = load_ai_config();
    if !cfg.has_provider() {
        let mut guard = state.lock();
        guard.open = true;
        guard.setup_open = true;
        guard.setup_dismissed = false;
        return;
    }
    let idx = {
        let mut guard = state.lock();
        if guard.busy {
            return;
        }
        guard.open = true;
        guard.busy = true;
        guard.entries.push(entry);
        guard.entries.len() - 1
    };
    std::thread::spawn(move || {
        let reply = run_provider_request(&cfg, &prompt, &page_title, &page_url, &page_excerpt);
        let mut guard = state.lock();
        guard.busy = false;
        match reply {
            Ok(text) => {
                if let Some(slot) = guard.entries.get_mut(idx) {
                    match slot {
                        AiEntry::Section { body, .. } => *body = Some(text),
                        AiEntry::FollowUp { answer, .. } => *answer = Some(text),
                    }
                }
            }
            Err(()) => {
                if guard.entries.len() == idx + 1 {
                    guard.entries.pop();
                }
                guard.setup_open = true;
                guard.setup_dismissed = false;
            }
        }
    });
}

pub fn run_section_action(
    heading: &str,
    prompt: &str,
    page_title: String,
    page_url: String,
    page_excerpt: String,
) {
    submit_request(
        AiEntry::Section {
            heading: heading.to_owned(),
            body: None,
        },
        prompt.to_owned(),
        page_title,
        page_url,
        page_excerpt,
    );
}

pub fn send_query(prompt: String, page_title: String, page_url: String, page_excerpt: String) {
    let trimmed = prompt.trim().to_owned();
    if trimmed.is_empty() {
        return;
    }
    submit_request(
        AiEntry::FollowUp {
            question: trimmed.clone(),
            answer: None,
        },
        trimmed,
        page_title,
        page_url,
        page_excerpt,
    );
}

fn build_context_prompt(prompt: &str, title: &str, url: &str, excerpt: &str) -> String {
    let mut out = String::new();
    out.push_str("You are Vayu, a concise editorial browser copilot. Use short, crisp sentences or clean bullet points.\n");
    if !title.is_empty() || !url.is_empty() {
        out.push_str(&format!("Page: {title} ({url})\n"));
    }
    if !excerpt.is_empty() {
        let capped: String = excerpt.chars().take(4000).collect();
        out.push_str(&format!("Content:\n{capped}\n"));
    }
    out.push_str(&format!("\nRequest:\n{prompt}"));
    out
}

fn run_provider_request(
    cfg: &VayuAiConfig,
    prompt: &str,
    title: &str,
    url: &str,
    excerpt: &str,
) -> Result<String, ()> {
    let full_prompt = build_context_prompt(prompt, title, url, excerpt);
    if let Some(api_key) = cfg.gemini_api_key.as_deref() {
        let model = cfg.model.as_deref().unwrap_or("gemini-2.5-flash");
        let endpoint = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{model}:generateContent?key={api_key}"
        );
        let payload = serde_json::json!({
            "contents": [{ "parts": [{ "text": full_prompt }] }]
        });
        return post_json(&endpoint, None, &payload, extract_gemini_text);
    }
    if let Some(base) = cfg.base_url.as_deref() {
        let model = cfg.model.as_deref().unwrap_or("llama3.2");
        let trimmed = base.trim_end_matches('/');
        if trimmed.contains("11434") && !trimmed.ends_with("/v1") {
            let endpoint = format!("{trimmed}/api/chat");
            let payload = serde_json::json!({
                "model": model,
                "stream": false,
                "messages": [{ "role": "user", "content": full_prompt }]
