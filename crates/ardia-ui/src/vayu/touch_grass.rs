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
