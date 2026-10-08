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
