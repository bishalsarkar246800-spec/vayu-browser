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
            });
            return post_json(&endpoint, None, &payload, extract_ollama_text);
        }
        let endpoint = format!("{trimmed}/chat/completions");
        let payload = serde_json::json!({
            "model": model,
            "messages": [{ "role": "user", "content": full_prompt }]
        });
        return post_json(
            &endpoint,
            cfg.openai_api_key.as_deref(),
            &payload,
            extract_openai_text,
        );
    }
    if let Some(api_key) = cfg.openai_api_key.as_deref() {
        let model = cfg.model.as_deref().unwrap_or("gpt-4o-mini");
        let payload = serde_json::json!({
            "model": model,
            "messages": [{ "role": "user", "content": full_prompt }]
        });
        return post_json(
            "https://api.openai.com/v1/chat/completions",
            Some(api_key),
            &payload,
            extract_openai_text,
        );
    }
    Err(())
}

fn post_json(
    endpoint: &str,
    bearer: Option<&str>,
    payload: &serde_json::Value,
    extract: fn(&serde_json::Value) -> Option<String>,
) -> Result<String, ()> {
    let body = payload.to_string();
    let mut cmd = Command::new("/usr/bin/curl");
    cmd.args([
        "-sS",
        "--max-time",
        "20",
        "-H",
        "Content-Type: application/json",
    ]);
    if let Some(token) = bearer {
        cmd.args(["-H", &format!("Authorization: Bearer {token}")]);
    }
    cmd.args(["-d", &body, endpoint]);
    let out = cmd.output().map_err(|_| ())?;
    if !out.status.success() {
        return Err(());
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let json = serde_json::from_str::<serde_json::Value>(&text).map_err(|_| ())?;
    extract(&json).ok_or(())
}

fn extract_gemini_text(json: &serde_json::Value) -> Option<String> {
    json.get("candidates")?
        .get(0)?
        .get("content")?
        .get("parts")?
        .get(0)?
        .get("text")?
        .as_str()
        .map(str::to_owned)
}

fn extract_openai_text(json: &serde_json::Value) -> Option<String> {
    json.get("choices")?
        .get(0)?
        .get("message")?
        .get("content")?
        .as_str()
        .map(str::to_owned)
}

fn extract_ollama_text(json: &serde_json::Value) -> Option<String> {
    json.get("message")?
        .get("content")?
        .as_str()
        .map(str::to_owned)
}

pub fn render_drawer(c: &Chrome, card: Rect) -> Option<AnyElement> {
    if !is_open() {
        return None;
    }
    let active_title = c
        .active
        .map(|tab| tab.display_title())
        .unwrap_or_else(|| "New Tab".to_owned());
    let active_url = c
        .active
        .map(|tab| tab.url.clone())
        .unwrap_or_default();
    Some(
        VayuAiDrawer {
            dark: c.look.dark,
            card,
            active_title,
            active_url,
        }
        .into_any_element(),
    )
}

#[derive(IntoElement)]
struct VayuAiDrawer {
    dark: bool,
    card: Rect,
    active_title: String,
    active_url: String,
}

impl RenderOnce for VayuAiDrawer {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let has_provider = load_ai_config().has_provider();
        let (busy, entries, show_setup) = {
            let guard = shared_state().lock();
            let setup = guard.setup_open || (!has_provider && !guard.setup_dismissed);
            (guard.busy, guard.entries.clone(), setup)
        };
        if busy {
            window.request_animation_frame();
        }
        let ink = hsla(if self.dark { OBSIDIAN_INK } else { IMPASTO_INK });
        let muted = hsla(if self.dark {
            OBSIDIAN_MUTED
        } else {
            IMPASTO_MUTED
        });
        let accent = hsla(if self.dark {
            OCHRE_GOLD
        } else {
            DEEP_PINE_TEAL
        });
        let hairline = hsla(if self.dark {
            ardia_theme::RgbaColor::white(0.10)
        } else {
            DEEP_PINE_TEAL.with_alpha(0.14)
        });
        let pill_bg = hsla(if self.dark {
            ardia_theme::RgbaColor::white(0.08)
        } else {
            ardia_theme::RgbaColor::rgba8(40, 89, 78, 0.08)
        });
        let pill_hover = hsla(if self.dark {
            ardia_theme::RgbaColor::white(0.15)
        } else {
            ardia_theme::RgbaColor::rgba8(110, 139, 87, 0.18)
        });

        let prompt_entity = window.use_keyed_state(
            SharedString::from("vayu-ai-drawer-prompt"),
            cx,
            |_window, cx| TextInput::new("Ask anything about this page...", cx),
        );
        let key_entity = window.use_keyed_state(
            SharedString::from("vayu-ai-key-input"),
            cx,
            |_window, cx| TextInput::new("Paste API key…", cx),
        );
        let send_entity = prompt_entity.clone();
        let save_key_entity = key_entity.clone();
        let send_title = self.active_title.clone();
        let send_url = self.active_url.clone();

        let drawer_h = (self.card.h - DRAWER_MARGIN * 2.0).max(260.0);
        let drawer_w = DRAWER_WIDTH.min((self.card.w - 24.0).max(268.0));
        let drawer_left = self.card.right() - drawer_w - DRAWER_MARGIN;
        let drawer_top = self.card.y + DRAWER_MARGIN;

        let quick_actions = [
            ("Summarize page", "Summary", "Summarize this page concisely."),
            (
                "Key takeaways",
                "Key Takeaways",
                "Extract the key takeaways as brief bullet points.",
            ),
        ];

        div()
            .id("vayu-ai-drawer")
            .debug_selector(|| "vayu-ai-drawer".into())
            .absolute()
            .left(px(drawer_left))
            .top(px(drawer_top))
            .w(px(drawer_w))
            .h(px(drawer_h))
            .child(
                vayu_liquid_glass_panel(18.0, self.dark)
                    .size_full()
                    .p(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_size(px(14.5))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(ink)
                                            .child("Ask Vayu"),
                                    )
                                    .child(
                                        div()
                                            .id("vayu-ai-setup-toggle")
                                            .px(px(7.0))
                                            .py(px(2.5))
                                            .rounded(px(999.0))
                                            .hover(move |s| s.bg(pill_hover))
                                            .cursor_pointer()
                                            .text_size(px(10.5))
                                            .text_color(muted)
                                            .on_click(|_, window, _| {
                                                let mut guard = shared_state().lock();
                                                guard.setup_open = !guard.setup_open;
                                                guard.setup_dismissed = false;
                                                window.refresh();
                                            })
                                            .child(if has_provider { "Provider" } else { "Connect" }),
                                    ),
                            )
                            .child(
                                div()
                                    .id("vayu-ai-close")
                                    .px(px(7.0))
                                    .py(px(3.0))
                                    .rounded(px(999.0))
                                    .hover(move |s| s.bg(pill_hover))
                                    .cursor_pointer()
                                    .text_size(px(11.5))
                                    .text_color(muted)
                                    .on_click(|_, window, _| {
                                        close_global();
                                        window.refresh();
                                    })
                                    .child("✕"),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .max_w(px(drawer_w - 36.0))
                                    .px(px(10.0))
                                    .py(px(4.5))
                                    .rounded(px(999.0))
                                    .bg(pill_bg)
                                    .text_size(px(11.0))
                                    .text_color(muted)
                                    .overflow_hidden()
                                    .child(self.active_title.clone()),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .children(quick_actions.into_iter().map(|(label, heading, query)| {
                                let title = self.active_title.clone();
                                let url = self.active_url.clone();
                                div()
                                    .id(SharedString::from(format!("vayu-ai-quick-{label}")))
                                    .px(px(11.0))
                                    .py(px(5.0))
                                    .rounded(px(999.0))
                                    .bg(pill_bg)
                                    .hover(move |s| s.bg(pill_hover))
                                    .cursor_pointer()
                                    .text_size(px(11.5))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(ink)
                                    .on_click(move |_, window, cx| {
                                        let clip = cx
                                            .read_from_clipboard()
                                            .and_then(|item| item.text())
                                            .unwrap_or_default();
                                        run_section_action(
                                            heading,
                                            query,
                                            title.clone(),
                                            url.clone(),
                                            clip,
                                        );
                                        window.refresh();
                                    })
                                    .child(label)
                            })),
                    )
                    .when(show_setup, |this| {
                        this.child(
                            div()
                                .id("vayu-ai-setup-strip")
                                .relative()
                                .p(px(10.0))
                                .rounded(px(12.0))
                                .bg(pill_bg)
                                .flex()
                                .flex_col()
                                .gap(px(7.0))
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::MEDIUM)
                                                .text_color(ink)
                                                .child("Connect AI Provider"),
                                        )
                                        .child(
                                            div()
                                                .id("vayu-ai-setup-dismiss")
                                                .cursor_pointer()
                                                .text_size(px(10.5))
                                                .text_color(muted)
                                                .on_click(|_, window, _| {
                                                    let mut guard = shared_state().lock();
                                                    guard.setup_open = false;
                                                    guard.setup_dismissed = true;
                                                    window.refresh();
                                                })
                                                .child("Dismiss"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .px(px(8.0))
                                                .py(px(4.5))
                                                .rounded(px(8.0))
                                                .bg(pill_bg)
                                                .child(key_entity),
                                        )
                                        .child(
                                            div()
                                                .id("vayu-ai-save-key")
                                                .px(px(9.0))
                                                .py(px(5.0))
                                                .rounded(px(8.0))
                                                .bg(hsla(DEEP_PINE_TEAL))
                                                .hover(|s| s.bg(hsla(SAGE_OLIVE)))
                                                .cursor_pointer()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(hsla(OBSIDIAN_INK))
                                                .on_click(move |_, window, cx| {
                                                    let key = save_key_entity.read(cx).text().trim().to_owned();
                                                    if !key.is_empty() && save_gemini_key(&key).is_ok() {
                                                        save_key_entity.update(cx, |input, cx| {
                                                            input.set_text(String::new(), false, cx);
                                                        });
                                                        let mut guard = shared_state().lock();
                                                        guard.setup_open = false;
                                                        guard.setup_dismissed = true;
                                                        window.refresh();
                                                    }
                                                })
                                                .child("Save"),
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .id("vayu-ai-local-11434")
                                                .px(px(8.0))
                                                .py(px(3.5))
                                                .rounded(px(999.0))
                                                .bg(pill_bg)
                                                .hover(move |s| s.bg(pill_hover))
                                                .cursor_pointer()
                                                .text_size(px(10.5))
                                                .text_color(muted)
                                                .on_click(|_, window, _| {
                                                    if save_local_endpoint("http://127.0.0.1:11434").is_ok() {
                                                        let mut guard = shared_state().lock();
                                                        guard.setup_open = false;
                                                        guard.setup_dismissed = true;
                                                        window.refresh();
                                                    }
                                                })
                                                .child("Use Local :11434"),
                                        )
                                        .child(
                                            div()
                                                .id("vayu-ai-local-8080")
                                                .px(px(8.0))
                                                .py(px(3.5))
                                                .rounded(px(999.0))
                                                .bg(pill_bg)
                                                .hover(move |s| s.bg(pill_hover))
                                                .cursor_pointer()
                                                .text_size(px(10.5))
                                                .text_color(muted)
                                                .on_click(|_, window, _| {
                                                    if save_local_endpoint("http://127.0.0.1:8080/v1").is_ok() {
                                                        let mut guard = shared_state().lock();
                                                        guard.setup_open = false;
                                                        guard.setup_dismissed = true;
                                                        window.refresh();
                                                    }
                                                })
                                                .child("Use Local :8080"),
                                        ),
                                ),
                        )
                    })
                    .child(
                        div()
                            .id("vayu-ai-editorial-canvas")
                            .relative()
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .flex()
                            .flex_col()
                            .gap(px(14.0))
                            .children(entries.into_iter().enumerate().map(|(idx, entry)| {
                                match entry {
                                    AiEntry::Section { heading, body } => {
                                        let copy_text = body.clone();
                                        div()
                                            .id(SharedString::from(format!("vayu-ai-sec-{idx}")))
                                            .flex()
                                            .flex_col()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .items_center()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_size(px(11.5))
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(accent)
                                                            .child(heading),
                                                    )
                                                    .when_some(copy_text, |this, text| {
                                                        this.child(
                                                            div()
                                                                .id(SharedString::from(format!(
                                                                    "vayu-ai-copy-sec-{idx}"
                                                                )))
                                                                .px(px(6.0))
                                                                .py(px(2.0))
                                                                .rounded(px(6.0))
                                                                .hover(move |s| s.bg(pill_hover))
                                                                .cursor_pointer()
                                                                .text_size(px(10.5))
                                                                .text_color(muted)
                                                                .on_click(move |_, _, cx| {
                                                                    cx.write_to_clipboard(
                                                                        ClipboardItem::new_string(
                                                                            text.clone(),
                                                                        ),
                                                                    );
                                                                })
                                                                .child("Copy"),
                                                        )
                                                    }),
                                            )
                                            .child(div().w_full().h(px(1.0)).bg(hairline))
                                            .child(
                                                div()
                                                    .text_size(px(12.5))
                                                    .line_height(px(18.5))
                                                    .text_color(if body.is_some() {
                                                        ink
                                                    } else {
                                                        muted
                                                    })
                                                    .child(
                                                        body.unwrap_or_else(|| {
                                                            "Reading page…".to_owned()
                                                        }),
                                                    ),
                                            )
                                    }
                                    AiEntry::FollowUp { question, answer } => {
                                        let copy_text = answer.clone();
                                        div()
                                            .id(SharedString::from(format!("vayu-ai-fu-{idx}")))
                                            .flex()
                                            .flex_col()
                                            .gap(px(8.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .justify_end()
                                                    .child(
                                                        div()
                                                            .max_w(px(drawer_w * 0.82))
                                                            .px(px(11.0))
                                                            .py(px(6.0))
                                                            .rounded(px(14.0))
                                                            .bg(pill_bg)
                                                            .text_size(px(12.0))
                                                            .text_color(ink)
                                                            .child(question),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .gap(px(4.0))
                                                    .child(
                                                        div()
                                                            .text_size(px(12.5))
                                                            .line_height(px(18.5))
                                                            .text_color(if answer.is_some() {
                                                                ink
                                                            } else {
                                                                muted
                                                            })
                                                            .child(
                                                                answer.unwrap_or_else(|| {
                                                                    "Thinking…".to_owned()
                                                                }),
                                                            ),
                                                    )
                                                    .when_some(copy_text, |this, text| {
                                                        this.child(
                                                            div()
                                                                .flex()
                                                                .justify_end()
                                                                .child(
                                                                    div()
                                                                        .id(SharedString::from(
                                                                            format!(
                                                                                "vayu-ai-copy-fu-{idx}"
                                                                            ),
                                                                        ))
                                                                        .px(px(6.0))
                                                                        .py(px(2.0))
                                                                        .rounded(px(6.0))
                                                                        .hover(move |s| {
                                                                            s.bg(pill_hover)
                                                                        })
                                                                        .cursor_pointer()
                                                                        .text_size(px(10.5))
                                                                        .text_color(muted)
                                                                        .on_click(
                                                                            move |_, _, cx| {
                                                                                cx.write_to_clipboard(
                                                                                    ClipboardItem::new_string(
                                                                                        text.clone(),
                                                                                    ),
                                                                                );
                                                                            },
                                                                        )
                                                                        .child("Copy"),
                                                                ),
                                                        )
                                                    }),
                                            )
                                    }
                                }
                            })),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .px(px(11.0))
                                    .py(px(7.0))
                                    .rounded(px(12.0))
                                    .bg(pill_bg)
                                    .child(prompt_entity),
                            )
                            .child(
                                div()
                                    .id("vayu-ai-send")
                                    .px(px(11.0))
                                    .py(px(7.0))
                                    .rounded(px(12.0))
                                    .bg(hsla(DEEP_PINE_TEAL))
                                    .hover(|s| s.bg(hsla(SAGE_OLIVE)))
                                    .cursor_pointer()
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(hsla(OBSIDIAN_INK))
                                    .on_click(move |_, window, cx| {
                                        let text = send_entity.read(cx).text().to_owned();
                                        if !text.trim().is_empty() {
                                            send_entity.update(cx, |input, cx| {
                                                input.set_text(String::new(), false, cx);
                                            });
                                            let clip = cx
                                                .read_from_clipboard()
                                                .and_then(|item| item.text())
                                                .unwrap_or_default();
                                            send_query(
                                                text,
                                                send_title.clone(),
                                                send_url.clone(),
                                                clip,
                                            );
                                            window.refresh();
                                        }
                                    })
                                    .child(if busy { "…" } else { "Ask" }),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extractor_reads_gemini_openai_and_ollama_shapes() {
        let gemini = serde_json::json!({
            "candidates": [{ "content": { "parts": [{ "text": "Hello from Gemini" }] } }]
        });
        assert_eq!(
            extract_gemini_text(&gemini).as_deref(),
            Some("Hello from Gemini")
        );
        let openai = serde_json::json!({
            "choices": [{ "message": { "content": "Hello from OpenAI" } }]
        });
        assert_eq!(
            extract_openai_text(&openai).as_deref(),
            Some("Hello from OpenAI")
        );
        let ollama = serde_json::json!({
            "message": { "content": "Hello from Ollama" }
        });
        assert_eq!(
            extract_ollama_text(&ollama).as_deref(),
            Some("Hello from Ollama")
        );
    }
}
