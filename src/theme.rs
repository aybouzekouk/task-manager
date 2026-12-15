//! The application's visual language: a Fluent / Windows 11 inspired palette
//! with light and dark variants. Every raw colour literal in the app lives
//! here; pages read colours from `Palette::global(cx)` (and `cx.theme()` for
//! GPUI Kit components, which are kept in sync by `apply`).

use gpui_kit::component::{Theme as KitTheme, ThemeMode};
use gpui_kit::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Appearance {
    Light,
    Dark,
}

impl Appearance {
    pub fn is_dark(self) -> bool {
        matches!(self, Appearance::Dark)
    }
}

fn hex(v: u32) -> Hsla {
    rgb(v).into()
}

fn ahex(v: u32, a: f32) -> Hsla {
    Hsla::from(rgb(v)).opacity(a)
}

#[derive(Clone)]
pub struct Palette {
    pub dark: bool,
    /// Window background behind the navigation rail and title bar (Mica-like).
    pub window_bg: Hsla,
    /// The main content panel.
    pub surface: Hsla,
    /// Subtle inset surface: table headers, hover wells, section strips.
    pub surface_alt: Hsla,
    /// Summary cards and raised surfaces.
    pub card: Hsla,
    pub border: Hsla,
    pub divider: Hsla,
    pub border_strong: Hsla,
    pub text: Hsla,
    pub text_secondary: Hsla,
    pub text_tertiary: Hsla,
    pub accent: Hsla,
    pub accent_hover: Hsla,
    pub accent_pressed: Hsla,
    pub on_accent: Hsla,
    pub nav_hover: Hsla,
    pub nav_selected: Hsla,
    pub row_hover: Hsla,
    pub row_selected: Hsla,
    pub row_selected_bar: Hsla,
    pub control_bg: Hsla,
    pub control_hover: Hsla,
    pub control_pressed: Hsla,
    pub control_border: Hsla,
    pub control_border_bottom: Hsla,
    pub input_bg: Hsla,
    pub input_border: Hsla,
    pub input_focus_border: Hsla,
    pub tooltip_bg: Hsla,
    pub tooltip_text: Hsla,
    pub danger: Hsla,
    pub danger_hover: Hsla,
    pub success: Hsla,
    pub warning: Hsla,
    pub info: Hsla,
    pub cpu: Hsla,
    pub mem: Hsla,
    pub disk: Hsla,
    pub net: Hsla,
    pub gpu: Hsla,
    pub graph_bg: Hsla,
    pub graph_grid: Hsla,
    pub graph_grid_major: Hsla,
    pub graph_border: Hsla,
    pub track: Hsla,
    pub heat: Hsla,
    /// Scrim behind dialogs.
    pub overlay: Hsla,
    pub shadow: Hsla,
    /// Highlight for matched search text.
    pub highlight: Hsla,
}

impl gpui::Global for Palette {}

impl Palette {
    pub fn global(cx: &App) -> &Palette {
        cx.global::<Palette>()
    }

    pub fn for_appearance(appearance: Appearance) -> Self {
        match appearance {
            Appearance::Light => Self::light(),
            Appearance::Dark => Self::dark(),
        }
    }

    pub fn light() -> Self {
        let accent = hex(0x0067C0);
        Self {
            dark: false,
            window_bg: hex(0xF3F3F3),
            surface: hex(0xFFFFFF),
            surface_alt: hex(0xF7F7F7),
            card: hex(0xFFFFFF),
            border: hex(0xE5E5E5),
            divider: hex(0xEDEDED),
            border_strong: hex(0xD4D4D4),
            text: hex(0x1B1B1B),
            text_secondary: hex(0x5D5D5D),
            text_tertiary: hex(0x868686),
            accent,
            accent_hover: hex(0x1975C5),
            accent_pressed: hex(0x005A9E),
            on_accent: hex(0xFFFFFF),
            nav_hover: hex(0xE8E8E8),
            nav_selected: ahex(0x0067C0, 0.10),
            row_hover: hex(0xF4F4F4),
            row_selected: hex(0xDCEAF7),
            row_selected_bar: hex(0x0067C0),
            control_bg: hex(0xFDFDFD),
            control_hover: hex(0xF6F6F6),
            control_pressed: hex(0xF0F0F0),
            control_border: hex(0xDADADA),
            control_border_bottom: hex(0xBDBDBD),
            input_bg: hex(0xFFFFFF),
            input_border: hex(0xD6D6D6),
            input_focus_border: hex(0x0067C0),
            tooltip_bg: hex(0x2B2B2B),
            tooltip_text: hex(0xFFFFFF),
            danger: hex(0xC42B1C),
            danger_hover: hex(0xD13426),
            success: hex(0x0F7B0F),
            warning: hex(0x9D5D00),
            info: hex(0x0067C0),
            cpu: hex(0x0078D4),
            mem: hex(0x8764B8),
            disk: hex(0x0F7B0F),
            net: hex(0x0E8A8A),
            gpu: hex(0xB4690E),
            graph_bg: hex(0xFFFFFF),
            graph_grid: ahex(0x000000, 0.055),
            graph_grid_major: ahex(0x000000, 0.10),
            graph_border: hex(0xD9D9D9),
            track: hex(0xE8E8E8),
            heat: hex(0xFFB900),
            overlay: ahex(0x000000, 0.32),
            shadow: ahex(0x000000, 0.16),
            highlight: ahex(0xFFD60A, 0.55),
        }
    }

    pub fn dark() -> Self {
        let accent = hex(0x62CDFF);
        Self {
            dark: true,
            window_bg: hex(0x202020),
            surface: hex(0x272727),
            surface_alt: hex(0x2D2D2D),
            card: hex(0x2E2E2E),
            border: hex(0x3C3C3C),
            divider: hex(0x363636),
            border_strong: hex(0x4A4A4A),
            text: hex(0xFFFFFF),
            text_secondary: hex(0xC8C8C8),
            text_tertiary: hex(0x9B9B9B),
            accent,
            accent_hover: hex(0x7AD6FF),
            accent_pressed: hex(0x4FB9EA),
            on_accent: hex(0x0A1A24),
            nav_hover: hex(0x2E2E2E),
            nav_selected: ahex(0x62CDFF, 0.14),
            row_hover: hex(0x2F2F2F),
            row_selected: hex(0x2B4761),
            row_selected_bar: hex(0x62CDFF),
            control_bg: hex(0x2F2F2F),
            control_hover: hex(0x383838),
            control_pressed: hex(0x2A2A2A),
            control_border: hex(0x474747),
            control_border_bottom: hex(0x5A5A5A),
            input_bg: hex(0x2B2B2B),
            input_border: hex(0x474747),
            input_focus_border: hex(0x62CDFF),
            tooltip_bg: hex(0xE8E8E8),
            tooltip_text: hex(0x1B1B1B),
            danger: hex(0xFF6B61),
            danger_hover: hex(0xFF857C),
            success: hex(0x6CCB5F),
            warning: hex(0xF2B45C),
            info: hex(0x62CDFF),
            cpu: hex(0x5CC2FF),
            mem: hex(0xB79CE8),
            disk: hex(0x6CCB5F),
            net: hex(0x54D8D2),
            gpu: hex(0xE9AE62),
            graph_bg: hex(0x222222),
            graph_grid: ahex(0xFFFFFF, 0.06),
            graph_grid_major: ahex(0xFFFFFF, 0.11),
            graph_border: hex(0x404040),
            track: hex(0x3A3A3A),
            heat: hex(0xF0A93B),
            overlay: ahex(0x000000, 0.5),
            shadow: ahex(0x000000, 0.5),
            highlight: ahex(0xFFD60A, 0.35),
        }
    }

    /// Shade a table cell by heat intensity `t` (0..=1).
    pub fn heat_bg(&self, base: Hsla, t: f32) -> Hsla {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.004 {
            base
        } else {
            let alpha = (t * 0.70).min(0.70);
            base.blend(self.heat.opacity(alpha))
        }
    }

    pub fn alpha(base: Hsla, other: Hsla, t: f32) -> Hsla {
        if t <= 0.0 {
            base
        } else {
            base.blend(other.opacity(t.clamp(0.0, 1.0)))
        }
    }
}

/// Apply an appearance to both our palette and the GPUI Kit theme so kit
/// components (buttons, inputs, dialogs, notifications...) share the look.
pub fn apply(cx: &mut App, appearance: Appearance) {
    cx.set_global(Palette::for_appearance(appearance));
    let mode = if appearance.is_dark() {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    };
    let _ = KitTheme::change(mode, None, cx);
    let pal = Palette::global(cx).clone();
    KitTheme::update(cx, |t| {
        t.colors.background = pal.surface;
        t.colors.foreground = pal.text;
        t.colors.border = pal.border;
        t.colors.input = pal.input_border;
        t.colors.ring = pal.accent;
        t.colors.primary = pal.accent;
        t.colors.primary_hover = pal.accent_hover;
        t.colors.primary_active = pal.accent_pressed;
        t.colors.primary_foreground = pal.on_accent;
        t.colors.secondary = pal.control_bg;
        t.colors.secondary_hover = pal.control_hover;
        t.colors.secondary_active = pal.control_pressed;
        t.colors.secondary_foreground = pal.text;
        t.colors.muted = pal.surface_alt;
        t.colors.muted_foreground = pal.text_secondary;
        t.colors.accent = pal.nav_selected;
        t.colors.accent_foreground = pal.text;
        t.colors.popover = pal.card;
        t.colors.popover_foreground = pal.text;
        t.colors.selection = pal.row_selected;
        t.colors.sidebar = pal.window_bg;
        t.colors.sidebar_foreground = pal.text;
        t.colors.sidebar_border = pal.border;
        t.colors.sidebar_accent = pal.nav_selected;
        t.colors.sidebar_accent_foreground = pal.text;
        t.colors.title_bar = pal.window_bg;
        t.colors.title_bar_border = pal.border;
        t.colors.window_border = pal.border;
        t.colors.list = pal.surface;
        t.colors.list_hover = pal.row_hover;
        t.colors.list_active = pal.row_selected;
        t.colors.list_active_border = pal.accent;
        t.colors.table = pal.surface;
        t.colors.table_head = pal.surface_alt;
        t.colors.table_head_foreground = pal.text_secondary;
        t.colors.table_hover = pal.row_hover;
        t.colors.table_active = pal.row_selected;
        t.colors.table_active_border = pal.accent;
        t.colors.table_even = pal.surface;
        t.colors.table_row_border = pal.divider;
        t.colors.danger = pal.danger;
        t.colors.danger_hover = pal.danger_hover;
        t.colors.danger_foreground = hex(0xFFFFFF);
        t.colors.danger_active = pal.danger;
        t.colors.success = pal.success;
        t.colors.warning = pal.warning;
        t.colors.info = pal.info;
        t.colors.link = pal.accent;
        t.colors.link_hover = pal.accent_hover;
        t.colors.chart_1 = pal.cpu;
        t.colors.chart_2 = pal.mem;
        t.colors.chart_3 = pal.disk;
        t.colors.chart_4 = pal.net;
        t.colors.chart_5 = pal.gpu;
        t.colors.chart_grid = pal.graph_grid;
        t.colors.caret = pal.accent;
        t.colors.scrollbar = pal.border;
        t.colors.scrollbar_thumb = pal.border_strong;
        t.font_family = "Noto Sans".into();
        t.font_size = px(14.);
        t.radius = px(6.);
        t.radius_lg = px(8.);
        t.window_radius = px(8.);
        // Native Windows 11 look uses flat surfaces with hairline borders.
        t.shadow = false;
        t.focus_ring = false;
    });
}
