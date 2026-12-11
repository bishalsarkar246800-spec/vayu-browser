use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use ardia_state::{BrowserState, TabId};
use ardia_theme::vayu::{
    DEEP_PINE_TEAL, IMPASTO_INK, IMPASTO_MUTED, OBSIDIAN_INK, OBSIDIAN_MUTED, OCHRE_GOLD,
    SAGE_OLIVE,
};
use gpui::{AnyElement, FontWeight, IntoElement, ParentElement, Styled, div, prelude::*};

use crate::msg::Msg;
use crate::primitives::controls::tooltip;
use crate::primitives::glass::vayu_liquid_glass_panel;
use crate::primitives::icons::{Icon, icon};
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub const ESTIMATED_MB_PER_SLEEPING_TAB: usize = 145;
pub const PILL_HEIGHT: f32 = 24.0;

static SESSION_BLOCKED: AtomicU64 = AtomicU64::new(0);
static POPOVER_OPEN: AtomicBool = AtomicBool::new(false);

pub fn session_blocked_count() -> u64 {
    SESSION_BLOCKED.load(Ordering::Relaxed)
}

pub fn record_session_blocked(delta: u64) {
    SESSION_BLOCKED.fetch_add(delta, Ordering::Relaxed);
}

pub fn toggle_popover() {
    POPOVER_OPEN.fetch_xor(true, Ordering::Relaxed);
}

pub fn close_popover() {
    POPOVER_OPEN.store(false, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SleepSummary {
    pub open_tabs: usize,
    pub asleep_tabs: usize,
    pub ram_saved_mb: usize,
}

pub fn sleep_summary(state: &BrowserState) -> SleepSummary {
    let mut open_tabs = 0usize;
    let mut asleep_tabs = 0usize;
    for tab in state.tabs.values() {
        if tab.live.peek {
            continue;
        }
        open_tabs += 1;
        if tab.page.is_asleep() {
            asleep_tabs += 1;
        }
    }
    SleepSummary {
        open_tabs,
        asleep_tabs,
        ram_saved_mb: asleep_tabs * ESTIMATED_MB_PER_SLEEPING_TAB,
    }
}

pub fn sleepable_background_tabs(state: &BrowserState, window_id: &str) -> Vec<TabId> {
    let active_id = state.active_tab(window_id).map(|t| t.id.as_str());
    state
        .tabs
        .values()
        .filter(|tab| {
            tab.window_id.as_str() == window_id
                && Some(tab.id.as_str()) != active_id
                && tab.pin.is_none()
                && !tab.live.peek
                && !tab.page.is_asleep()
                && !tab.url.is_empty()
        })
        .map(|tab| tab.id.clone())
        .collect()
}

pub fn shield_pill(c: &Chrome) -> AnyElement {
    let dark = c.look.dark;
    let blocked = session_blocked_count();
    let blocker = c.host.content_blocker();
    let shield_on = blocker.as_ref().is_none_or(|b| b.enabled);
    let shield_color = hsla(if shield_on {
        if dark { SAGE_OLIVE } else { DEEP_PINE_TEAL }
    } else {
        OCHRE_GOLD
    });
    let ink = hsla(if dark { OBSIDIAN_INK } else { IMPASTO_INK });
    let hover_bg = hsla(if dark {
        ardia_theme::RgbaColor::white(0.11)
    } else {
        DEEP_PINE_TEAL.with_alpha(0.11)
    });
    let hover_border = hsla(if dark {
        ardia_theme::RgbaColor::white(0.22)
    } else {
        DEEP_PINE_TEAL.with_alpha(0.26)
    });
    let tip = format!("Vayu Shield • {blocked} blocked this session");
    div()
        .id("vayu-shield-pill")
        .debug_selector(|| "vayu-shield-pill".into())
        .h(px(PILL_HEIGHT))
        .px(px(7.0))
        .rounded(px(PILL_HEIGHT / 2.0))
        .border(px(1.0))
        .border_color(gpui::transparent_black())
        .hover(move |s| s.bg(hover_bg).border_color(hover_border))
        .flex()
        .items_center()
        .gap(px(5.0))
        .cursor_pointer()
        .tooltip(tooltip(tip.into(), c.p))
        .child(icon(Icon::Shield, 13.5, shield_color))
        .when(blocked > 0, |this| {
            this.child(
                div()
                    .text_size(px(11.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(ink)
                    .child(blocked.to_string()),
            )
        })
        .on_click(|_, window, _| {
            toggle_popover();
            window.refresh();
        })
        .into_any_element()
}

pub fn render_popover(c: &Chrome, card: Rect) -> Option<AnyElement> {
    if !POPOVER_OPEN.load(Ordering::Relaxed) {
        return None;
    }
    let dark = c.look.dark;
    let blocked = session_blocked_count();
    let summary = sleep_summary(c.state);
    let idle = sleepable_background_tabs(c.state, c.window.id.as_str());
    let blocker = c.host.content_blocker();
    let shield_on = blocker.as_ref().is_none_or(|b| b.enabled);
    let ink = hsla(if dark { OBSIDIAN_INK } else { IMPASTO_INK });
    let muted = hsla(if dark { OBSIDIAN_MUTED } else { IMPASTO_MUTED });
    let chip_bg = hsla(if dark {
        ardia_theme::RgbaColor::white(0.08)
    } else {
        ardia_theme::RgbaColor::rgba8(40, 89, 78, 0.08)
    });
    let chip_hover = hsla(if dark {
        ardia_theme::RgbaColor::white(0.15)
    } else {
        ardia_theme::RgbaColor::rgba8(110, 139, 87, 0.18)
    });
    let width = 248.0;
    let left = (card.right() - width - 12.0).max(card.x + 12.0);
    let top = card.y + 44.0;
    let idle_count = idle.len();

    Some(
        div()
            .id("vayu-shield-popover")
            .debug_selector(|| "vayu-shield-popover".into())
            .absolute()
            .left(px(left))
            .top(px(top))
            .w(px(width))
            .child(
                vayu_liquid_glass_panel(14.0, dark)
                    .p(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(12.5))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(ink)
                                    .child(if shield_on {
                                        "Vayu Shield Active"
                                    } else {
                                        "Vayu Shield Paused"
                                    }),
                            )
                            .child(
                                div()
                                    .id("vayu-shield-close")
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .rounded(px(6.0))
                                    .hover(move |s| s.bg(chip_hover))
                                    .cursor_pointer()
                                    .text_size(px(11.0))
                                    .text_color(muted)
                                    .on_click(|_, window, _| {
                                        close_popover();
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
                            .justify_between()
                            .text_size(px(11.5))
                            .child(div().text_color(muted).child("Blocked this session"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(ink)
                                    .child(blocked.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(11.5))
                            .child(div().text_color(muted).child("Sleeping tabs"))
                            .child(
                                div()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(ink)
                                    .child(summary.asleep_tabs.to_string()),
                            ),
                    )
                    .when(idle_count > 0, |this| {
                        this.child(
                            div()
                                .id("vayu-shield-sleep-now")
                                .relative()
                                .mt(px(2.0))
                                .px(px(10.0))
                                .py(px(6.0))
                                .rounded(px(8.0))
                                .bg(chip_bg)
                                .hover(move |s| s.bg(chip_hover))
                                .cursor_pointer()
                                .text_size(px(11.5))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(ink)
                                .on_click(c.emit.click(Msg::SleepFromMenu(idle)))
                                .child(format!("Sleep {idle_count} idle tab(s)")),
                        )
                    }),
            )
            .into_any_element(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ram_estimate_scales_linearly_with_sleeping_tabs() {
        let state = BrowserState::default();
        let s = sleep_summary(&state);
        assert_eq!(s.ram_saved_mb, s.asleep_tabs * ESTIMATED_MB_PER_SLEEPING_TAB);
        assert_eq!(session_blocked_count(), 0);
    }
}
