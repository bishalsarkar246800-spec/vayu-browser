use ardia_state::model::{SidebarSide, TabLayout};
use ardia_state::settings::SettingsPatch;
use ardia_state::{Action, ProfileId, ProfilePatch, WindowId};
use ardia_theme::vayu::{
    DEEP_PINE_TEAL, IMPASTO_INK, IMPASTO_MUTED, OBSIDIAN_INK, OBSIDIAN_MUTED, OCHRE_GOLD,
    SAGE_OLIVE,
};
use ardia_theme::{ProfileColor, RgbaColor};
use gpui::{
    AnyElement, App, BoxShadow, ElementId, FontWeight, Hsla, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window, div, linear_color_stop,
    linear_gradient, point, prelude::*, rgba,
};

use crate::look::Palette;
use crate::msg::{Emit, Msg};
use crate::primitives::a11y::Accessible;
use crate::primitives::controls::{Segmented, tooltip};
use crate::primitives::glass::vayu_liquid_glass_panel;
use crate::primitives::icons::{Icon, icon};
use crate::primitives::text_input::TextInput;
use crate::primitives::theme_bridge::hsla;
use crate::scale::px;
use crate::vayu::touch_grass::{PINE_TEAL_GLOW, SUNSET_CORAL, vayu_luminous_ring};
use crate::window::chrome::Chrome;

pub const INSET: f32 = 16.0;
pub const BUTTON: f32 = 30.0;
pub const GLYPH: f32 = 14.0;
pub const GLYPH_DROP: f32 = 1.5;
pub const PANEL_WIDTH: f32 = 412.0;
pub const PANEL_PRIORITY: usize = 3;
pub const PANEL_RADIUS: f32 = 20.0;
pub const PANEL_GAP_ABOVE_BUTTON: f32 = 10.0;
pub const PANEL_PAD: f32 = 18.0;
pub const SWATCH: f32 = 34.0;
pub const SWATCH_GAP: f32 = 10.0;
pub const LAYOUT_PREVIEW: f32 = 58.0;
pub const OFF_OPACITY: f32 = 0.42;
pub const TITLE: &str = "Vayu Liquid Glass Studio";
pub const SUBTITLE: &str = "Craft your painterly pigment, glass depth, and tab layout.";
pub const LAYOUTS: &str = "Navigation Layout";
pub const SIDE: &str = "Sidebar edge";

#[derive(Clone, Copy)]
pub struct VayuPigment {
    pub id: &'static str,
    pub name: &'static str,
    pub hex: &'static str,
    pub rgb: RgbaColor,
    pub preset: ProfileColor,
}

pub const VAYU_PIGMENTS: [VayuPigment; 7] = [
    VayuPigment {
        id: "pine-canopy",
        name: "Pine Canopy",
        hex: "#28594E",
        rgb: RgbaColor::rgb8(40, 89, 78),
        preset: ProfileColor::Green,
    },
    VayuPigment {
        id: "sunset-vermilion",
        name: "Sunset Vermilion",
        hex: "#E87A54",
        rgb: RgbaColor::rgb8(232, 122, 84),
        preset: ProfileColor::Red,
    },
    VayuPigment {
        id: "ochre-sun",
        name: "Ochre Sun",
        hex: "#E5B54F",
        rgb: RgbaColor::rgb8(229, 181, 79),
        preset: ProfileColor::Yellow,
    },
    VayuPigment {
        id: "sage-impasto",
        name: "Sage Impasto",
        hex: "#6E8B57",
        rgb: RgbaColor::rgb8(110, 139, 87),
        preset: ProfileColor::Blue,
    },
    VayuPigment {
        id: "mist-horizon",
        name: "Mist Horizon",
        hex: "#7FA6B8",
        rgb: RgbaColor::rgb8(127, 166, 184),
        preset: ProfileColor::Purple,
    },
    VayuPigment {
        id: "warm-canvas",
        name: "Warm Canvas",
        hex: "#EAE2D3",
        rgb: RgbaColor::rgb8(234, 226, 211),
        preset: ProfileColor::Orange,
    },
    VayuPigment {
        id: "obsidian-glass",
        name: "Obsidian Glass",
        hex: "#141817",
        rgb: RgbaColor::rgb8(20, 24, 23),
        preset: ProfileColor::Neutral,
    },
];

pub fn parse_hex_color(raw: &str) -> Option<RgbaColor> {
    let clean = raw.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).ok()?;
    let g = u8::from_str_radix(&clean[2..4], 16).ok()?;
    let b = u8::from_str_radix(&clean[4..6], 16).ok()?;
    Some(RgbaColor::rgb8(r, g, b))
}

struct PersonalizeUi {
    open: bool,
    hex_open: bool,
    focus: gpui::FocusHandle,
}

#[derive(Clone, Copy)]
struct StudioInk {
    title: Hsla,
    subtitle: Hsla,
    tile: Hsla,
    tile_lit: Hsla,
    tile_border: Hsla,
    tile_border_selected: Hsla,
    preview: Hsla,
    preview_border: Hsla,
    track: Hsla,
}

fn studio_ink(dark: bool) -> StudioInk {
    let c = |value: u32| Hsla::from(rgba(value));
    if dark {
        StudioInk {
            title: hsla(OBSIDIAN_INK),
            subtitle: hsla(OBSIDIAN_MUTED),
            tile: c(0xFFFFFF0D),
            tile_lit: c(0xFFFFFF18),
            tile_border: c(0xFFFFFF18),
            tile_border_selected: hsla(OCHRE_GOLD.with_alpha(0.65)),
            preview: c(0xFFFFFF0A),
            preview_border: c(0xFFFFFF1C),
            track: c(0xFFFFFF2A),
        }
    } else {
        StudioInk {
            title: hsla(IMPASTO_INK),
            subtitle: hsla(IMPASTO_MUTED),
            tile: c(0xFFFFFFB8),
            tile_lit: c(0xFFFFFFE6),
            tile_border: hsla(DEEP_PINE_TEAL.with_alpha(0.14)),
            tile_border_selected: hsla(DEEP_PINE_TEAL.with_alpha(0.55)),
            preview: hsla(DEEP_PINE_TEAL.with_alpha(0.05)),
            preview_border: hsla(DEEP_PINE_TEAL.with_alpha(0.14)),
            track: hsla(DEEP_PINE_TEAL.with_alpha(0.24)),
        }
    }
}

#[derive(IntoElement)]
pub struct PersonalizeCorner {
    window: WindowId,
    profile: Option<ProfileId>,
    chosen: Option<ProfileColor>,
    stored: Option<ardia_theme::ProfileTheme>,
    layout: TabLayout,
    side: SidebarSide,
    glass_tint_with_theme: bool,
    glass_tint_amount: f64,
    dark: bool,
    p: Palette,
    emit: Emit,
}

impl PersonalizeCorner {
    pub fn new(c: &Chrome) -> Self {
        let profile = c.window.profile_id.clone();
        let shown = c.state.profile(profile.as_str());
        let stored = shown.and_then(|p| p.theme.as_deref().cloned());
        let chosen = shown.map(|p| p.color.preset());
        PersonalizeCorner {
            window: c.window.id.clone(),
            profile: shown.map(|_| profile),
            chosen,
            stored,
            layout: c.state.tab_layout(c.window.id.as_str()),
            side: c.state.settings.sidebar_side,
            glass_tint_with_theme: c.state.settings.glass_tint_with_theme,
            glass_tint_amount: c.state.settings.glass_tint_amount,
            dark: c.look.dark,
            p: *c.p,
            emit: c.emit.clone(),
        }
    }
}

fn apply_pigment(
    emit: &Emit,
    profile: Option<ProfileId>,
    preset: Option<ProfileColor>,
    rgb: RgbaColor,
    window: &mut Window,
    cx: &mut App,
) {
    let Some(profile) = profile else {
        return;
    };
    let theme = crate::theme_editor::preset_starting_theme(rgb);
    emit.send(
        Msg::Store(Action::UpdateProfile {
            profile,
            patch: ProfilePatch {
                color: preset,
                theme: Some(Some(std::sync::Arc::new(theme))),
                ..ProfilePatch::default()
            },
        }),
        window,
        cx,
    );
}

fn pigment_matches(corner: &PersonalizeCorner, pigment: VayuPigment) -> bool {
    if let Some(stored) = corner.stored.as_ref()
        && let Some(first) = stored.look.stops.first().map(|stop| stop.color.to_rgba())
    {
        return (first.r - pigment.rgb.r).abs() < 0.04
            && (first.g - pigment.rgb.g).abs() < 0.04
            && (first.b - pigment.rgb.b).abs() < 0.04;
    }
    corner.chosen == Some(pigment.preset)
}

fn pigment_orb(
    pigment: VayuPigment,
    selected: bool,
    dark: bool,
    profile: Option<ProfileId>,
    emit: &Emit,
    p: &Palette,
) -> AnyElement {
    let fill = hsla(pigment.rgb);
    let rim = hsla(if dark {
        RgbaColor::white(0.32)
    } else {
        DEEP_PINE_TEAL.with_alpha(0.22)
    });
    let emit = emit.clone();
    let tip = format!("{} ({})", pigment.name, pigment.hex);
    div()
        .id(SharedString::from(format!("personalize-color:{}", pigment.id)))
        .debug_selector(move || format!("personalize-color:{}", pigment.id))
        .relative()
        .flex_none()
        .size(px(SWATCH))
        .rounded_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .tooltip(tooltip(tip.into(), p))
        .when(selected, |this| {
            this.child(vayu_luminous_ring(
                SharedString::from(format!("vayu-swatch-ring:{}", pigment.id)),
                SWATCH / 2.0,
                dark,
                0.95,
            ))
        })
        .child(
            div()
                .relative()
                .size(px(if selected { SWATCH - 4.0 } else { SWATCH - 2.0 }))
                .rounded_full()
                .bg(fill)
                .border(px(1.0))
                .border_color(rim)
                .shadow(vec![BoxShadow {
                    color: hsla(RgbaColor::rgba8(0, 0, 0, 0.24)),
                    offset: point(px(0.0), px(2.0)),
                    blur_radius: px(8.0),
                    spread_radius: px(0.0),
                    inset: false,
                }])
                .child(
                    div()
                        .absolute()
                        .top(px(3.0))
                        .left(px(6.0))
                        .w(px(10.0))
                        .h(px(4.0))
                        .rounded_full()
                        .bg(hsla(RgbaColor::white(0.34))),
                ),
        )
        .on_click(move |_, window, cx| {
            apply_pigment(
                &emit,
                profile.clone(),
                Some(pigment.preset),
                pigment.rgb,
                window,
                cx,
            );
        })
        .into_any_element()
}

fn mini_window(kind: TabLayout, side: SidebarSide, ink: StudioInk) -> AnyElement {
    let bars = [1.0_f32, 0.78, 0.88];
    let rail = div()
        .flex_none()
        .w(px(28.))
        .h_full()
        .p(px(5.))
        .flex()
        .flex_col()
        .gap(px(4.))
        .children(bars.map(|share| {
            div()
                .h(px(3.5))
                .w(gpui::relative(share))
                .rounded(px(2.))
                .bg(ink.track)
        }));
    let strip = div()
        .flex_none()
        .h(px(12.))
        .w_full()
        .px(px(5.))
        .flex()
        .items_center()
        .gap(px(4.))
        .children(bars.map(|share| {
            div()
                .h(px(3.5))
                .w(px(24. * share))
                .rounded(px(2.))
                .bg(ink.track)
        }));
    let page = div()
        .flex_1()
        .m(px(4.))
        .rounded(px(4.))
        .border(px(0.5))
        .border_color(ink.preview_border)
        .bg(ink.preview);
    let body = match (kind, side) {
        (TabLayout::Top, _) => div().size_full().flex().flex_col().child(strip).child(page),
        (TabLayout::Sidebar, SidebarSide::Right) => {
            div().size_full().flex().child(page).child(rail)
        }
        (TabLayout::Sidebar, _) => div().size_full().flex().child(rail).child(page),
    };
    div()
        .h(px(LAYOUT_PREVIEW))
        .rounded(px(10.))
        .overflow_hidden()
        .border(px(1.))
        .border_color(ink.preview_border)
        .bg(ink.preview)
        .child(body)
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn layout_card(
    id: &'static str,
    kind: TabLayout,
    side: SidebarSide,
    title: &'static str,
    subtitle: &'static str,
    selected: bool,
    dark: bool,
    window: WindowId,
    emit: &Emit,
    ink: StudioInk,
) -> AnyElement {
    let emit = emit.clone();
    let lit = ink.tile_lit;
    div()
        .id(id)
        .a11y(crate::primitives::a11y::Role::RadioButton, title)
        .a11y_toggled(selected)
        .debug_selector(move || id.into())
        .relative()
        .flex_1()
        .rounded(px(14.))
        .cursor_pointer()
        .on_click(move |_, w, cx| {
            if !selected {
                emit.send(
                    Msg::Store(Action::SetTabLayout {
                        window: Some(window.clone()),
                        layout: kind,
                    }),
                    w,
                    cx,
                );
            }
        })
        .when(selected, |this| {
            this.child(vayu_luminous_ring(
                SharedString::from(format!("vayu-layout-ring:{id}")),
                14.0,
                dark,
                0.78,
            ))
        })
        .child(
            div()
                .relative()
                .p(px(10.))
                .gap(px(8.))
                .flex()
                .flex_col()
                .rounded(px(14.))
                .border(px(1.))
                .border_color(if selected {
                    ink.tile_border_selected
                } else {
                    ink.tile_border
                })
                .bg(if selected { lit } else { ink.tile })
                .hover(move |style| style.bg(lit))
                .child(mini_window(kind, side, ink))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(1.))
                        .child(
                            div()
                                .text_size(px(12.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ink.title)
                                .child(title),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(ink.subtitle)
                                .child(subtitle),
                        ),
                ),
        )
        .into_any_element()
}

fn translucency_tier(amount: f64) -> usize {
    if amount < 0.52 {
        0
    } else if amount < 0.76 {
        1
    } else {
        2
    }
}

fn panel(
    corner: &PersonalizeCorner,
    hex_open: bool,
    ui: gpui::Entity<PersonalizeUi>,
    hex_entity: gpui::Entity<TextInput>,
    focus: gpui::FocusHandle,
    close: impl Fn(&mut Window, &mut App) + 'static,
) -> AnyElement {
    let p = &corner.p;
    let dark = corner.dark;
    let ink = studio_ink(dark);
    let side_on = corner.layout == TabLayout::Sidebar;
    let side_emit = corner.emit.clone();
    let tint_emit = corner.emit.clone();
    let blur_emit = corner.emit.clone();
    let hex_emit = corner.emit.clone();
    let reset_emit = corner.emit.clone();
    let hex_profile = corner.profile.clone();
    let reset_profile = corner.profile.clone();
    let toggle_hex_ui = ui.clone();
    let apply_hex_entity = hex_entity.clone();
    let tint_on = corner.glass_tint_with_theme;
    let tier = translucency_tier(corner.glass_tint_amount);

    let pill_bg = hsla(if dark {
        RgbaColor::white(0.08)
    } else {
        DEEP_PINE_TEAL.with_alpha(0.08)
    });
    let pill_active = hsla(if dark {
        PINE_TEAL_GLOW.with_alpha(0.28)
    } else {
        DEEP_PINE_TEAL.with_alpha(0.18)
    });
    let pill_hover = hsla(if dark {
        RgbaColor::white(0.14)
    } else {
        SAGE_OLIVE.with_alpha(0.18)
    });
    let pill_border = hsla(if dark {
        RgbaColor::white(0.14)
    } else {
        DEEP_PINE_TEAL.with_alpha(0.14)
    });

    let catcher = div()
        .id("personalize-catcher")
        .a11y_button("Close Personalize")
        .absolute()
        .inset_0()
        .occlude()
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            close(window, cx);
        });

    let header_wash = div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(76.0))
        .bg(linear_gradient(
            135.0,
            linear_color_stop(
                hsla(SUNSET_CORAL.with_alpha(if dark { 0.12 } else { 0.10 })),
                0.0,
            ),
            linear_color_stop(
                hsla(PINE_TEAL_GLOW.with_alpha(if dark { 0.14 } else { 0.10 })),
                1.0,
            ),
        ));

    let sheet = vayu_liquid_glass_panel(PANEL_RADIUS, dark)
        .id("personalize-panel")
        .debug_selector(|| "personalize-panel".into())
        .absolute()
        .right(px(INSET))
        .bottom(px(INSET + BUTTON + PANEL_GAP_ABOVE_BUTTON))
        .w(px(PANEL_WIDTH))
        .occlude()
        .track_focus(&focus)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            if !window.default_prevented() && focus.contains_focused(window, cx) {
                window.focus(&focus, cx);
            }
            cx.stop_propagation();
        })
        .child(header_wash)
        .child(
            div()
                .relative()
                .p(px(PANEL_PAD))
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .items_start()
                        .justify_between()
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(3.0))
                                .child(
                                    div()
                                        .text_size(px(15.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(ink.title)
                                        .child(TITLE),
                                )
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .line_height(px(16.0))
                                        .text_color(ink.subtitle)
                                        .child(SUBTITLE),
                                ),
                        )
                        .when(corner.stored.is_some(), |this| {
                            this.child(
                                div()
                                    .id("vayu-studio-reset")
                                    .px(px(8.0))
                                    .py(px(3.5))
                                    .rounded(px(999.0))
                                    .bg(pill_bg)
                                    .hover(move |s| s.bg(pill_hover))
                                    .cursor_pointer()
                                    .text_size(px(10.5))
                                    .text_color(ink.subtitle)
                                    .on_click(move |_, window, cx| {
                                        if let Some(profile) = reset_profile.clone() {
                                            reset_emit.send(
                                                Msg::Store(Action::UpdateProfile {
                                                    profile,
                                                    patch: ProfilePatch {
                                                        theme: Some(None),
                                                        ..ProfilePatch::default()
                                                    },
                                                }),
                                                window,
                                                cx,
                                            );
                                        }
                                    })
                                    .child("Reset"),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(ink.subtitle)
                                        .child("Painterly Pigments"),
                                )
                                .child(
                                    div()
                                        .id("vayu-studio-hex-toggle")
                                        .px(px(9.0))
                                        .py(px(3.5))
                                        .rounded(px(999.0))
                                        .bg(if hex_open { pill_active } else { pill_bg })
                                        .border(px(1.0))
                                        .border_color(pill_border)
                                        .hover(move |s| s.bg(pill_hover))
                                        .cursor_pointer()
                                        .text_size(px(10.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(ink.title)
                                        .on_click(move |_, _, cx| {
                                            toggle_hex_ui.update(cx, |s, cx| {
                                                s.hex_open = !s.hex_open;
                                                cx.notify();
                                            });
                                        })
                                        .child("Custom Hex"),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(SWATCH_GAP))
                                .children(VAYU_PIGMENTS.into_iter().map(|pigment| {
                                    pigment_orb(
                                        pigment,
                                        pigment_matches(corner, pigment),
                                        dark,
                                        corner.profile.clone(),
                                        &corner.emit,
                                        p,
                                    )
                                })),
                        )
                        .when(hex_open, |this| {
                            this.child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .px(px(10.0))
                                            .py(px(5.0))
                                            .rounded(px(10.0))
                                            .bg(pill_bg)
                                            .border(px(1.0))
                                            .border_color(pill_border)
                                            .child(hex_entity),
                                    )
                                    .child(
                                        div()
                                            .id("vayu-studio-hex-apply")
                                            .px(px(11.0))
                                            .py(px(5.5))
                                            .rounded(px(10.0))
                                            .bg(hsla(DEEP_PINE_TEAL))
                                            .hover(|s| s.bg(hsla(SAGE_OLIVE)))
                                            .cursor_pointer()
                                            .text_size(px(11.0))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(hsla(OBSIDIAN_INK))
                                            .on_click(move |_, window, cx| {
                                                let raw = apply_hex_entity.read(cx).text().to_owned();
                                                if let Some(rgb) = parse_hex_color(&raw) {
                                                    apply_pigment(
                                                        &hex_emit,
                                                        hex_profile.clone(),
                                                        None,
                                                        rgb,
                                                        window,
                                                        cx,
                                                    );
                                                }
                                            })
                                            .child("Apply"),
                                    ),
                            )
                        }),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(ink.title)
                                        .child("Glass Translucency"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(px(4.0))
                                        .children(
                                            [
                                                ("Soft", 0.42_f64, 0usize),
                                                ("Balanced", 0.65_f64, 1usize),
                                                ("Deep", 0.85_f64, 2usize),
                                            ]
                                            .into_iter()
                                            .map(|(label, value, idx)| {
                                                let emit = blur_emit.clone();
                                                let active = tier == idx;
                                                div()
                                                    .id(SharedString::from(format!(
                                                        "vayu-glass-tier-{label}"
                                                    )))
                                                    .px(px(9.0))
                                                    .py(px(4.0))
                                                    .rounded(px(999.0))
                                                    .bg(if active { pill_active } else { pill_bg })
                                                    .border(px(1.0))
                                                    .border_color(if active {
                                                        ink.tile_border_selected
                                                    } else {
                                                        pill_border
                                                    })
                                                    .hover(move |s| s.bg(pill_hover))
                                                    .cursor_pointer()
                                                    .text_size(px(11.0))
                                                    .font_weight(if active {
                                                        FontWeight::SEMIBOLD
                                                    } else {
                                                        FontWeight::NORMAL
                                                    })
                                                    .text_color(ink.title)
                                                    .on_click(move |_, window, cx| {
                                                        emit.send(
                                                            Msg::Store(Action::UpdateSettings {
                                                                patch: SettingsPatch::new().set(
                                                                    "glassTintAmount",
                                                                    value,
                                                                ),
                                                                from_sync: false,
                                                            }),
                                                            window,
                                                            cx,
                                                        );
                                                    })
                                                    .child(label)
                                            }),
                                        ),
                                ),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_size(px(11.5))
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(ink.title)
                                        .child("Ambient Tint"),
                                )
                                .child(
                                    div()
                                        .id("vayu-ambient-tint-toggle")
                                        .px(px(12.0))
                                        .py(px(4.0))
                                        .rounded(px(999.0))
                                        .bg(if tint_on { pill_active } else { pill_bg })
                                        .border(px(1.0))
                                        .border_color(if tint_on {
                                            ink.tile_border_selected
                                        } else {
                                            pill_border
                                        })
                                        .hover(move |s| s.bg(pill_hover))
                                        .cursor_pointer()
                                        .text_size(px(11.0))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(ink.title)
                                        .on_click(move |_, window, cx| {
                                            tint_emit.send(
                                                Msg::Store(Action::UpdateSettings {
                                                    patch: SettingsPatch::new()
                                                        .set("glassTintWithTheme", !tint_on),
                                                    from_sync: false,
                                                }),
                                                window,
                                                cx,
                                            );
                                        })
                                        .child(if tint_on { "On" } else { "Off" }),
                                ),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(9.0))
                        .child(
                            div()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(ink.subtitle)
                                .child(LAYOUTS),
                        )
                        .child(
                            div()
                                .id("personalize-tab-layout")
                                .a11y(crate::primitives::a11y::Role::RadioGroup, "Tab layout")
                                .flex()
                                .gap(px(10.0))
                                .child(layout_card(
                                    "personalize-layout-top",
                                    TabLayout::Top,
                                    SidebarSide::Left,
                                    "Top Tabs",
                                    "Horizontal glass strip",
                                    !side_on,
                                    dark,
                                    corner.window.clone(),
                                    &corner.emit,
                                    ink,
                                ))
                                .child(layout_card(
                                    "personalize-layout-sidebar",
                                    TabLayout::Sidebar,
                                    corner.side,
                                    "Vertical Sidebar",
                                    "Docked glass rail",
                                    side_on,
                                    dark,
                                    corner.window.clone(),
                                    &corner.emit,
                                    ink,
                                )),
                        )
                        .when(side_on, |this| {
                            this.child(
                                div()
                                    .px(px(2.0))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_size(px(11.0))
                                            .text_color(ink.subtitle)
                                            .child(SIDE),
                                    )
                                    .child(
                                        Segmented::new(
                                            "personalize-side",
                                            usize::from(corner.side == SidebarSide::Right),
                                            p,
                                        )
                                        .option("Left", None)
                                        .option("Right", None)
                                        .on_select(
                                            move |index, window, cx| {
                                                let side =
                                                    if index == 1 { "right" } else { "left" };
                                                side_emit.send(
                                                    Msg::Store(Action::UpdateSettings {
                                                        patch: SettingsPatch::new()
                                                            .set("sidebarSide", side),
                                                        from_sync: false,
                                                    }),
                                                    window,
                                                    cx,
                                                );
                                            },
                                        ),
                                    ),
                            )
                        }),
                ),
        );

    div()
        .absolute()
        .inset_0()
        .child(catcher)
        .child(sheet)
        .into_any_element()
}

impl RenderOnce for PersonalizeCorner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(
            ElementId::Name(SharedString::from(format!(
                "personalize:{}",
                self.window.as_str()
            ))),
            cx,
            |_, cx| PersonalizeUi {
                open: false,
                hex_open: false,
                focus: cx.focus_handle(),
            },
        );
        let hex_entity = window.use_keyed_state(
            SharedString::from(format!("vayu-studio-hex:{}", self.window.as_str())),
            cx,
            |_, cx| TextInput::new("#28594E", cx),
        );
        let open = state.read(cx).open;
        let hex_open = state.read(cx).hex_open;
        let panel_focus = state.read(cx).focus.clone();
        let editor_ui = state.clone();
        let p = self.p;
        let toggle = state.clone();
        let close = state;
        let glyph = if open { p.icon } else { p.text_tertiary };
        let hover = p.toolbar_hover;
        let pressed = p.toolbar_pressed;
        div()
            .absolute()
            .inset_0()
            .when(open, |this| {
                this.child(
                    gpui::deferred(panel(
                        &self,
                        hex_open,
                        editor_ui,
                        hex_entity,
                        panel_focus,
                        move |_, cx| {
                            close.update(cx, |open, cx| {
                                open.open = false;
                                cx.notify();
                            })
                        },
                    ))
                    .with_priority(PANEL_PRIORITY),
                )
            })
            .child(
                div()
                    .id("ntp-customize")
                    .a11y_button("Personalize")
                    .aria_expanded(open)
                    .debug_selector(|| "ntp-customize".into())
                    .absolute()
                    .right(px(INSET))
                    .bottom(px(INSET - GLYPH_DROP))
                    .size(px(BUTTON))
                    .rounded_full()
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .when(open, |this| this.bg(hover))
                    .hover(move |style| style.bg(hover))
                    .active(move |style| style.bg(pressed))
                    .tooltip(tooltip("Vayu Liquid Glass Studio".into(), &p))
                    .on_click(move |_, _, cx| {
                        toggle.update(cx, |open, cx| {
                            open.open = !open.open;
                            cx.notify();
                        })
                    })
                    .child(icon(Icon::Palette, GLYPH, glyph)),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_parser_reads_valid_six_digit_pigments() {
        assert_eq!(parse_hex_color("#28594E"), Some(RgbaColor::rgb8(40, 89, 78)));
        assert_eq!(parse_hex_color("E87A54"), Some(RgbaColor::rgb8(232, 122, 84)));
        assert_eq!(parse_hex_color("#123"), None);
        assert_eq!(parse_hex_color("zzzzzz"), None);
    }

    #[test]
    fn curated_palette_has_seven_distinct_pigments() {
        assert_eq!(VAYU_PIGMENTS.len(), 7);
        assert_eq!(VAYU_PIGMENTS[0].name, "Pine Canopy");
        assert_eq!(VAYU_PIGMENTS[6].name, "Obsidian Glass");
    }
}
