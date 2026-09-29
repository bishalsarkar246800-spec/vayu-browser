use std::process::Command;
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use ardia_theme::RgbaColor;
use ardia_theme::vayu::{
    DEEP_PINE_TEAL, IMPASTO_INK, IMPASTO_MUTED, OBSIDIAN_INK, OBSIDIAN_MUTED, OCHRE_GOLD,
    SAGE_OLIVE,
};
use gpui::{
    Animation, AnimationExt, AnyElement, ClipboardItem, FontWeight, IntoElement, ParentElement,
    SharedString, Styled, div, linear_color_stop, linear_gradient, prelude::*,
};
use parking_lot::Mutex;

use crate::primitives::glass::vayu_liquid_glass_panel;
use crate::primitives::text_input::TextInput;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::vayu::storage::{VayuAiConfig, load_ai_config, save_gemini_key, save_local_endpoint};
use crate::vayu::touch_grass::{PINE_TEAL_GLOW, SUNSET_CORAL, vayu_luminous_ring};
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub const DRAWER_WIDTH: f32 = 356.0;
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

fn save_inline_provider(raw: &str) -> std::io::Result<()> {
    let trimmed = raw.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        save_local_endpoint(trimmed)
    } else {
        save_gemini_key(trimmed)
    }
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
        let (busy, entries, setup_open) = {
            let guard = shared_state().lock();
            (guard.busy, guard.entries.clone(), guard.setup_open)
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
            RgbaColor::white(0.10)
        } else {
            DEEP_PINE_TEAL.with_alpha(0.14)
        });
        let pill_bg = hsla(if self.dark {
            RgbaColor::white(0.08)
        } else {
            DEEP_PINE_TEAL.with_alpha(0.08)
        });
        let pill_border = hsla(if self.dark {
            RgbaColor::white(0.14)
        } else {
            DEEP_PINE_TEAL.with_alpha(0.14)
        });
        let pill_hover = hsla(if self.dark {
            RgbaColor::white(0.15)
        } else {
            SAGE_OLIVE.with_alpha(0.18)
        });
        let prompt_inner_bg = hsla(if self.dark {
            RgbaColor::rgba8(20, 26, 25, 0.84)
        } else {
            RgbaColor::rgba8(249, 245, 236, 0.90)
        });

        let prompt_entity = window.use_keyed_state(
            SharedString::from("vayu-ai-drawer-prompt"),
            cx,
            |_window, cx| TextInput::new("Ask anything about this page...", cx),
        );
        let key_entity = window.use_keyed_state(
            SharedString::from("vayu-ai-key-input"),
            cx,
            |_window, cx| TextInput::new("API key or local URL…", cx),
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
            ("Summarize", "Summary", "Summarize this page concisely."),
            (
                "Key Takeaways",
                "Key Takeaways",
                "Extract the key takeaways as brief bullet points.",
            ),
        ];

        let panel_fill = hsla(if self.dark {
            RgbaColor::rgba8(18, 25, 24, 0.70)
        } else {
            RgbaColor::rgba8(247, 243, 232, 0.80)
        });
        let panel_rim = hsla(if self.dark {
            RgbaColor::white(0.14)
        } else {
            RgbaColor::white(0.58)
        });
        let full_wash = div()
            .absolute()
            .inset_0()
            .rounded(px(18.0))
            .bg(linear_gradient(
                180.0,
                linear_color_stop(
                    hsla(SUNSET_CORAL.with_alpha(if self.dark { 0.12 } else { 0.10 })),
                    0.0,
                ),
                linear_color_stop(
                    hsla(DEEP_PINE_TEAL.with_alpha(if self.dark { 0.14 } else { 0.10 })),
                    1.0,
                ),
            ));

        let status_dot = hsla(if has_provider {
            PINE_TEAL_GLOW
        } else {
            OCHRE_GOLD
        });

        div()
            .id("vayu-ai-drawer")
            .debug_selector(|| "vayu-ai-drawer".into())
            .absolute()
            .left(px(drawer_left))
            .top(px(drawer_top))
            .w(px(drawer_w))
            .h(px(drawer_h))
            .bg(gpui::transparent_black())
            .rounded(px(18.0))
            .overflow_hidden()
            .child(
                vayu_liquid_glass_panel(18.0, self.dark)
                    .size_full()
                    .bg(panel_fill)
                    .border(px(1.0))
                    .border_color(panel_rim)
                    .child(full_wash)
                    .child(
                        div()
                            .relative()
                            .size_full()
                            .p(px(16.0))
                            .flex()
                            .flex_col()
                            .gap(px(12.0))
                            .child(
                                div()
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
                                                    .text_size(px(15.0))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(ink)
                                                    .child("Ask Vayu"),
                                            )
                                            .child(
                                                div()
                                                    .id("vayu-ai-setup-toggle")
                                                    .px(px(8.0))
                                                    .py(px(3.0))
                                                    .rounded(px(999.0))
                                                    .bg(pill_bg)
                                                    .border(px(1.0))
                                                    .border_color(pill_border)
                                                    .hover(move |s| s.bg(pill_hover))
                                                    .cursor_pointer()
                                                    .flex()
                                                    .items_center()
                                                    .gap(px(5.0))
                                                    .on_click(|_, window, _| {
                                                        let mut guard = shared_state().lock();
                                                        guard.setup_open = !guard.setup_open;
                                                        window.refresh();
                                                    })
                                                    .child(
                                                        div()
                                                            .size(px(6.0))
                                                            .rounded_full()
                                                            .bg(status_dot),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_size(px(10.5))
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(muted)
                                                            .child(if has_provider {
                                                                "Ready"
                                                            } else {
                                                                "Setup"
                                                            }),
                                                    ),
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
                            .when(setup_open, |this| {
                                this.child(
                                    div()
                                        .id("vayu-ai-setup-inline")
                                        .flex()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .px(px(9.0))
                                                .py(px(5.0))
                                                .rounded(px(10.0))
                                                .bg(pill_bg)
                                                .border(px(1.0))
                                                .border_color(pill_border)
                                                .child(key_entity),
                                        )
                                        .child(
                                            div()
                                                .id("vayu-ai-save-key")
                                                .px(px(10.0))
                                                .py(px(5.5))
                                                .rounded(px(10.0))
                                                .bg(hsla(DEEP_PINE_TEAL))
                                                .hover(|s| s.bg(hsla(SAGE_OLIVE)))
                                                .cursor_pointer()
                                                .text_size(px(11.0))
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(hsla(OBSIDIAN_INK))
                                                .on_click(move |_, window, cx| {
                                                    let raw =
                                                        save_key_entity.read(cx).text().to_owned();
                                                    if !raw.trim().is_empty()
                                                        && save_inline_provider(&raw).is_ok()
                                                    {
                                                        save_key_entity.update(cx, |input, cx| {
                                                            input.set_text(
                                                                String::new(),
                                                                false,
                                                                cx,
                                                            );
                                                        });
                                                        let mut guard = shared_state().lock();
                                                        guard.setup_open = false;
                                                        window.refresh();
                                                    }
                                                })
                                                .child("Save"),
                                        ),
                                )
                            })
                            .child(
                                div()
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
                                            .border(px(1.0))
                                            .border_color(pill_border)
                                            .text_size(px(11.0))
                                            .text_color(muted)
                                            .overflow_hidden()
                                            .child(self.active_title.clone()),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(7.0))
                                    .children(quick_actions.into_iter().map(
                                        |(label, heading, query)| {
                                            let title = self.active_title.clone();
                                            let url = self.active_url.clone();
                                            div()
                                                .id(SharedString::from(format!(
                                                    "vayu-ai-quick-{label}"
                                                )))
                                                .px(px(12.0))
                                                .py(px(5.5))
                                                .rounded(px(999.0))
                                                .bg(pill_bg)
                                                .border(px(1.0))
                                                .border_color(pill_border)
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
                                        },
                                    )),
                            )
                            .child(
                                div()
                                    .id("vayu-ai-editorial-canvas")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .flex()
                                    .flex_col()
                                    .gap(px(16.0))
                                    .children(entries.into_iter().enumerate().map(|(idx, entry)| {
                                        let duration =
                                            Duration::from_millis(240 + ((idx as u64) * 55).min(220));
                                        let block = match entry {
                                            AiEntry::Section { heading, body } => {
                                                let copy_text = body.clone();
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "vayu-ai-sec-{idx}"
                                                    )))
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
                                                                    .text_size(px(11.5))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .text_color(accent)
                                                                    .child(heading),
                                                            )
                                                            .when_some(copy_text, |this, text| {
                                                                this.child(
                                                                    div()
                                                                        .id(SharedString::from(
                                                                            format!(
                                                                                "vayu-ai-copy-sec-{idx}"
                                                                            ),
                                                                        ))
                                                                        .px(px(7.0))
                                                                        .py(px(2.5))
                                                                        .rounded(px(999.0))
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
                                                                )
                                                            }),
                                                    )
                                                    .child(div().w_full().h(px(1.0)).bg(hairline))
                                                    .child(
                                                        div()
                                                            .text_size(px(13.0))
                                                            .line_height(px(20.0))
                                                            .text_color(if body.is_some() {
                                                                ink
                                                            } else {
                                                                muted
                                                            })
                                                            .child(body.unwrap_or_else(|| {
                                                                "Reading page…".to_owned()
                                                            })),
                                                    )
                                            }
                                            AiEntry::FollowUp { question, answer } => {
                                                let copy_text = answer.clone();
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "vayu-ai-fu-{idx}"
                                                    )))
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
                                                                    .px(px(12.0))
                                                                    .py(px(6.5))
                                                                    .rounded(px(14.0))
                                                                    .bg(pill_bg)
                                                                    .border(px(1.0))
                                                                    .border_color(pill_border)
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
                                                                    .text_size(px(13.0))
                                                                    .line_height(px(20.0))
                                                                    .text_color(
                                                                        if answer.is_some() {
                                                                            ink
                                                                        } else {
                                                                            muted
                                                                        },
                                                                    )
                                                                    .child(
                                                                        answer.unwrap_or_else(
                                                                            || {
                                                                                "Thinking…"
                                                                                    .to_owned()
                                                                            },
                                                                        ),
                                                                    ),
                                                            )
                                                            .when_some(copy_text, |this, text| {
                                                                this.child(
                                                                    div()
                                                                        .flex()
                                                                        .justify_end()
                                                                        .child(
                                                                            div()
                                                                                .id(SharedString::from(format!(
                                                                                    "vayu-ai-copy-fu-{idx}"
                                                                                )))
                                                                                .px(px(7.0))
                                                                                .py(px(2.5))
                                                                                .rounded(px(999.0))
                                                                                .hover(move |s| {
                                                                                    s.bg(pill_hover)
                                                                                })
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
                                                                        ),
                                                                )
                                                            }),
                                                    )
                                            }
                                        };
                                        if crate::sidebar::motion_clock::still() {
                                            block.into_any_element()
                                        } else {
                                            block
                                                .with_animation(
                                                    SharedString::from(format!(
                                                        "vayu-ai-entry-fade-{idx}"
                                                    )),
                                                    Animation::new(duration),
                                                    |el, t| el.opacity(0.2 + 0.8 * t),
                                                )
                                                .into_any_element()
                                        }
                                    })),
                            )
                            .child(
                                div()
                                    .relative()
                                    .rounded(px(14.0))
                                    .child(vayu_luminous_ring(
                                        "vayu-ai-prompt-aura",
                                        14.0,
                                        self.dark,
                                        0.85,
                                    ))
                                    .child(
                                        div()
                                            .relative()
                                            .rounded(px(14.0))
                                            .bg(prompt_inner_bg)
                                            .p(px(5.0))
                                            .flex()
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                div()
                                                    .flex_1()
                                                    .min_w_0()
                                                    .px(px(8.0))
                                                    .py(px(4.0))
                                                    .child(prompt_entity),
                                            )
                                            .child(
                                                div()
                                                    .id("vayu-ai-send")
                                                    .px(px(12.0))
                                                    .py(px(6.5))
                                                    .rounded(px(10.0))
                                                    .bg(linear_gradient(
                                                        135.0,
                                                        linear_color_stop(hsla(SUNSET_CORAL), 0.0),
                                                        linear_color_stop(hsla(OCHRE_GOLD), 1.0),
                                                    ))
                                                    .hover(|s| s.opacity(0.92))
                                                    .cursor_pointer()
                                                    .text_size(px(11.5))
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(hsla(IMPASTO_INK))
                                                    .on_click(move |_, window, cx| {
                                                        let text =
                                                            send_entity.read(cx).text().to_owned();
                                                        if !text.trim().is_empty() {
                                                            send_entity.update(cx, |input, cx| {
                                                                input.set_text(
                                                                    String::new(),
                                                                    false,
                                                                    cx,
                                                                );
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
