use std::sync::{Arc, OnceLock};
use std::time::Duration;

use ardia_state::tabs::Tab;
use ardia_theme::RgbaColor;
use ardia_theme::vayu::{
    DEEP_PINE_TEAL, IMPASTO_INK, OBSIDIAN_INK, OCHRE_GOLD, SAGE_OLIVE, VayuSkyPhase,
};
use chrono::Timelike as _;
use gpui::{
    Animation, AnimationExt, AnyElement, BoxShadow, FontWeight, Image, ImageFormat, IntoElement,
    ObjectFit, ParentElement, SharedString, Styled, div, img, linear_color_stop, linear_gradient,
    point, prelude::*,
};

use crate::msg::Msg;
use crate::primitives::glass::vayu_liquid_glass_panel;
use crate::primitives::text_input::TextInput;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::vayu::storage;
use crate::window::chrome::Chrome;
use crate::window::layout::Rect;

pub const SUNSET_CORAL: RgbaColor = RgbaColor::rgb8(232, 122, 84);
pub const PINE_TEAL_GLOW: RgbaColor = RgbaColor::rgb8(75, 163, 145);

pub const WORKSPACES: [(&str, &str); 4] = [
    ("GitHub", "https://github.com"),
    ("Docs", "https://developer.mozilla.org"),
    ("YouTube", "https://www.youtube.com"),
    ("Wikipedia", "https://en.wikipedia.org"),
];

pub fn canvas_image(dark: bool) -> Arc<Image> {
    static DARK_CANVAS: OnceLock<Arc<Image>> = OnceLock::new();
    static LIGHT_CANVAS: OnceLock<Arc<Image>> = OnceLock::new();
    if dark {
        Arc::clone(DARK_CANVAS.get_or_init(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/vayu_ntp_canvas_dark.png").to_vec(),
            ))
        }))
    } else {
        Arc::clone(LIGHT_CANVAS.get_or_init(|| {
            Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("../../assets/vayu_ntp_canvas_light.png").to_vec(),
            ))
        }))
    }
}

pub fn vayu_aura_color(phase: f32) -> RgbaColor {
    let stops = [SUNSET_CORAL, OCHRE_GOLD, PINE_TEAL_GLOW];
    let wrapped = phase.rem_euclid(1.0) * 3.0;
    let idx = (wrapped.floor() as usize) % 3;
    let next = (idx + 1) % 3;
    let t = wrapped.fract();
    let a = stops[idx];
    let b = stops[next];
    RgbaColor {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: 1.0,
    }
}

pub fn vayu_luminous_ring(
    id: impl Into<SharedString>,
    radius: f32,
    dark: bool,
    intensity: f32,
) -> AnyElement {
    let id = id.into();
    let ring_alpha = (if dark { 0.82 } else { 0.72 }) * intensity;
    let bloom_alpha = (if dark { 0.28 } else { 0.20 }) * intensity;
    let base = div()
        .absolute()
        .inset(px(-1.5))
        .rounded(px(radius + 1.5));
    if crate::sidebar::motion_clock::still() {
        let c1 = hsla(SUNSET_CORAL.with_alpha(ring_alpha));
        let c2 = hsla(PINE_TEAL_GLOW.with_alpha(ring_alpha));
        return base
            .bg(linear_gradient(
                135.0,
                linear_color_stop(c1, 0.0),
                linear_color_stop(c2, 1.0),
            ))
            .shadow(vec![BoxShadow {
                color: hsla(OCHRE_GOLD.with_alpha(bloom_alpha)),
                offset: point(px(0.0), px(2.0)),
                blur_radius: px(22.0),
                spread_radius: px(1.0),
                inset: false,
            }])
            .into_any_element();
    }
    base.with_animation(
        id,
        Animation::new(Duration::from_millis(6400)).repeat(),
        move |el, t| {
            let angle = t * 360.0;
            let c1 = vayu_aura_color(t);
            let c2 = vayu_aura_color(t + 0.38);
            let breath = 0.84 + 0.16 * (t * std::f32::consts::TAU).sin();
            el.bg(linear_gradient(
                angle,
                linear_color_stop(hsla(c1.with_alpha(ring_alpha * breath)), 0.0),
                linear_color_stop(hsla(c2.with_alpha(ring_alpha * breath)), 1.0),
            ))
            .shadow(vec![
                BoxShadow {
                    color: hsla(c1.with_alpha(bloom_alpha * breath)),
                    offset: point(px(0.0), px(0.0)),
                    blur_radius: px(24.0),
                    spread_radius: px(1.5),
                    inset: false,
                },
                BoxShadow {
                    color: hsla(c2.with_alpha(bloom_alpha * 0.72 * breath)),
                    offset: point(px(0.0), px(4.0)),
                    blur_radius: px(32.0),
                    spread_radius: px(0.0),
                    inset: false,
                },
            ])
        },
    )
    .into_any_element()
}

pub fn current_sky_phase() -> (VayuSkyPhase, String) {
    let now = chrono::Local::now();
    let phase = VayuSkyPhase::from_hour(now.hour());
    let clock = now.format("%H:%M").to_string();
    (phase, clock)
}

pub fn touch_grass_backdrop(_page: Rect, dark: bool) -> AnyElement {
    let (phase, _) = current_sky_phase();
    let (zenith, horizon, accent) = phase.sky_stops(dark);
    let glaze_top = if dark { 0.22 } else { 0.14 };
    let glaze_bottom = if dark { 0.16 } else { 0.10 };
    let canvas_opacity = if dark { 0.90 } else { 0.95 };

    let ambient_veil = div().absolute().inset_0().bg(linear_gradient(
        180.0,
        linear_color_stop(hsla(zenith.with_alpha(glaze_top)), 0.0),
        linear_color_stop(hsla(horizon.with_alpha(glaze_bottom)), 1.0),
    ));

    let breathing_glow = if crate::sidebar::motion_clock::still() {
        div()
            .absolute()
            .inset_0()
            .bg(hsla(accent.with_alpha(if dark { 0.05 } else { 0.04 })))
            .into_any_element()
    } else {
        div()
            .absolute()
            .inset_0()
            .with_animation(
                SharedString::from("vayu-canvas-breath"),
                Animation::new(Duration::from_millis(9000)).repeat(),
                move |el, t| {
                    let wave = 0.5 - 0.5 * (t * std::f32::consts::TAU).cos();
                    let alpha = if dark {
                        0.02 + 0.06 * wave
                    } else {
                        0.02 + 0.05 * wave
                    };
                    el.bg(linear_gradient(
                        180.0,
                        linear_color_stop(hsla(accent.with_alpha(0.0)), 0.0),
                        linear_color_stop(hsla(accent.with_alpha(alpha)), 1.0),
                    ))
                },
            )
            .into_any_element()
    };

    div()
        .id("vayu-touch-grass-canvas")
        .debug_selector(|| "vayu-touch-grass-canvas".into())
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(
            img(canvas_image(dark))
                .absolute()
                .inset_0()
                .size_full()
                .object_fit(ObjectFit::Cover)
                .opacity(canvas_opacity),
        )
        .child(ambient_veil)
        .child(breathing_glow)
        .into_any_element()
}

#[derive(IntoElement)]
pub struct VayuHub {
    dark: bool,
    bar: Rect,
    page: Rect,
    tab_id: ardia_state::TabId,
    emit: crate::msg::Emit,
}

impl VayuHub {
    pub fn new(c: &Chrome, page: Rect, bar: Rect, tab: &Tab) -> Self {
        Self {
            dark: c.look.dark,
            bar,
            page,
            tab_id: tab.id.clone(),
            emit: c.emit.clone(),
        }
    }
}

impl RenderOnce for VayuHub {
    fn render(self, window: &mut gpui::Window, cx: &mut gpui::App) -> impl IntoElement {
        let ink = hsla(if self.dark { OBSIDIAN_INK } else { IMPASTO_INK });
        let pill_bg = hsla(if self.dark {
            RgbaColor::rgba8(22, 30, 28, 0.52)
        } else {
            RgbaColor::rgba8(247, 243, 232, 0.68)
        });
        let pill_border = hsla(if self.dark {
            RgbaColor::white(0.14)
        } else {
            DEEP_PINE_TEAL.with_alpha(0.14)
        });
        let pill_hover_bg = hsla(if self.dark {
            RgbaColor::rgba8(34, 48, 44, 0.72)
        } else {
            RgbaColor::rgba8(255, 252, 245, 0.88)
        });
        let pill_hover_border = hsla(if self.dark {
            OCHRE_GOLD.with_alpha(0.45)
        } else {
            DEEP_PINE_TEAL.with_alpha(0.32)
        });
        let pill_shadow = vec![BoxShadow {
            color: hsla(if self.dark {
                PINE_TEAL_GLOW.with_alpha(0.26)
            } else {
                DEEP_PINE_TEAL.with_alpha(0.16)
            }),
            offset: point(px(0.0), px(4.0)),
            blur_radius: px(14.0),
            spread_radius: px(0.0),
            inset: false,
        }];

        let notes_open_state = window.use_keyed_state(
            SharedString::from("vayu-hub-notes-open"),
            cx,
            |_, _| false,
        );
        let notes_open = *notes_open_state.read(cx);

        let scratch_entity = window.use_keyed_state(
            SharedString::from("vayu-hub-scratchpad-input"),
            cx,
            |_window, cx| {
                let mut input = TextInput::new("Write a quick note…", cx);
                let initial = storage::load_scratchpad().text;
                if !initial.is_empty() {
                    input.set_text(initial, false, cx);
                }
                input
            },
        );
        let current_note = scratch_entity.read(cx).text().to_owned();
        let saved_state = window.use_keyed_state(
            SharedString::from("vayu-hub-scratchpad-saved"),
            cx,
            |_, _| current_note.clone(),
        );
        if current_note != *saved_state.read(cx) {
            storage::save_scratchpad(&current_note);
            saved_state.update(cx, |saved, _| {
                *saved = current_note.clone();
            });
        }

        let hub_top = (self.bar.bottom() + 18.0).min((self.page.h - 110.0).max(self.bar.bottom()));
        let hub_w = self.bar.w.clamp(380.0, 680.0);
        let hub_left = ((self.page.w - hub_w) / 2.0).max(16.0);
        let tab_id = self.tab_id.clone();
        let emit = self.emit.clone();
        let toggle_notes = notes_open_state.clone();
        let notes_shadow = pill_shadow.clone();

        let ai_inner_bg = hsla(if self.dark {
            RgbaColor::rgba8(20, 32, 30, 0.86)
        } else {
            RgbaColor::rgba8(250, 246, 238, 0.90)
        });
        let ai_hover_bg = hsla(if self.dark {
            SAGE_OLIVE.with_alpha(0.38)
        } else {
            RgbaColor::rgba8(255, 252, 245, 0.98)
        });

        div()
            .id("vayu-hub-anchor")
            .debug_selector(|| "vayu-hub".into())
            .absolute()
            .left(px(hub_left))
            .top(px(hub_top))
            .w(px(hub_w))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .gap(px(8.0))
                    .children(WORKSPACES.into_iter().map(|(name, url)| {
                        let tab_id = tab_id.clone();
                        let emit = emit.clone();
                        let hover_shadow = pill_shadow.clone();
                        div()
                            .id(SharedString::from(format!("vayu-ws-{name}")))
                            .px(px(13.0))
                            .py(px(6.0))
                            .rounded(px(999.0))
                            .bg(pill_bg)
                            .border(px(1.0))
                            .border_color(pill_border)
                            .hover(move |s| {
                                s.bg(pill_hover_bg)
                                    .border_color(pill_hover_border)
                                    .shadow(hover_shadow)
                            })
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(ink)
                            .on_click(emit.click(Msg::Navigate {
                                tab: tab_id,
                                input: url.to_owned(),
                            }))
                            .child(name)
                    }))
                    .child(
                        div()
                            .id("vayu-hub-notes-toggle")
                            .px(px(13.0))
                            .py(px(6.0))
                            .rounded(px(999.0))
                            .bg(if notes_open { pill_hover_bg } else { pill_bg })
                            .border(px(1.0))
                            .border_color(if notes_open {
                                pill_hover_border
                            } else {
                                pill_border
                            })
                            .hover(move |s| {
                                s.bg(pill_hover_bg)
                                    .border_color(pill_hover_border)
                                    .shadow(notes_shadow)
                            })
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(ink)
                            .on_click(move |_, window, cx| {
                                toggle_notes.update(cx, |open, _| *open = !*open);
                                window.refresh();
                            })
                            .child("Notes"),
                    )
                    .child(
                        div()
                            .id("vayu-hub-open-ai")
                            .relative()
                            .rounded(px(999.0))
                            .cursor_pointer()
                            .on_click(move |_, window, _| {
                                crate::vayu::ai_drawer::toggle_global();
                                window.refresh();
                            })
                            .child(vayu_luminous_ring(
                                "vayu-ask-ai-pill-ring",
                                999.0,
                                self.dark,
                                0.82,
                            ))
                            .child(
                                div()
                                    .relative()
                                    .px(px(13.0))
                                    .py(px(6.0))
                                    .rounded(px(999.0))
                                    .bg(ai_inner_bg)
                                    .hover(move |s| s.bg(ai_hover_bg))
                                    .text_size(px(12.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(ink)
                                    .child("Ask AI ⌘⇧A"),
                            ),
                    ),
            )
            .when(notes_open, |this| {
                this.child(
                    vayu_liquid_glass_panel(14.0, self.dark)
                        .w(px(hub_w.min(520.0)))
                        .px(px(12.0))
                        .py(px(8.0))
                        .child(div().relative().child(scratch_entity)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn painterly_canvases_embed_valid_png_headers() {
        assert!(canvas_image(true).bytes().starts_with(b"\x89PNG"));
        assert!(canvas_image(false).bytes().starts_with(b"\x89PNG"));
    }

    #[test]
    fn aura_color_cycles_smoothly_across_stops() {
        let start = vayu_aura_color(0.0);
        let mid = vayu_aura_color(1.0 / 3.0);
        let end = vayu_aura_color(2.0 / 3.0);
        assert!((start.r - SUNSET_CORAL.r).abs() < 1e-4);
        assert!((mid.r - OCHRE_GOLD.r).abs() < 1e-4);
        assert!((end.g - PINE_TEAL_GLOW.g).abs() < 1e-4);
    }
}
