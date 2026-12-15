//! Shared widgets: app icons, sparklines, headers and small building blocks.

use std::rc::Rc;

use gpui_kit::assets::IconName as I;
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::theme::Palette;

pub const NAV_W_EXPANDED: f32 = 212.0;
pub const NAV_W_COLLAPSED: f32 = 52.0;

pub fn icon(name: I, size: f32, color: Hsla) -> Icon {
    Icon::new(name).with_size(px(size)).text_color(color)
}

fn hx(v: u32, alpha: f32) -> Hsla {
    Hsla::from(rgb(v)).opacity(alpha)
}

/// Choose a Lucide glyph for an app from its desktop icon/id hint and name.
pub fn icon_for_app(hint: &str, name: &str) -> I {
    let s = format!("{hint} {name}").to_lowercase();
    let has = |k: &str| s.contains(k);
    if has("firefox") {
        I::Flame
    } else if has("terminal") || has("console") || has("bash") || has("shell") {
        I::SquareTerminal
    } else if has("nautilus") || has("files") || has("file manager") || has("org.gnome.nautilus") {
        I::Folder
    } else if has("chrom") || has("brave") || has("edge") || has("browser") || has("epiphany") {
        I::Globe
    } else if has("settings") || has("control-center") || has("tweaks") {
        I::Settings
    } else if has("code") || has("vscodium") || has("zed") || has("cursor") || has("editor") {
        I::Code
    } else if has("spotify") || has("music") || has("rhythmbox") || has("audio") || has("sound") {
        I::Music
    } else if has("vlc") || has("video") || has("mpv") || has("totem") || has("film") {
        I::Play
    } else if has("thunderbird") || has("mail") || has("evolution") {
        I::Mail
    } else if has("calc") {
        I::Calculator
    } else if has("calendar") {
        I::Calendar
    } else if has("weather") {
        I::CloudSun
    } else if has("map") {
        I::Map
    } else if has("software") || has("store") || has("snap") || has("update") || has("package") {
        I::ShoppingBag
    } else if has("gimp")
        || has("inkscape")
        || has("blender")
        || has("image")
        || has("photo")
        || has("eog")
        || has("shotwell")
        || has("draw")
    {
        I::Image
    } else if has("steam") || has("game") {
        I::Gamepad2
    } else if has("disk") || has("baobab") || has("partition") {
        I::HardDrive
    } else if has("network") || has("wifi") || has("nm-") || has("connection") {
        I::Wifi
    } else if has("chat") || has("discord") || has("slack") || has("message") {
        I::MessageCircle
    } else if has("docker") {
        I::Box
    } else if has("archive") || has("zip") {
        I::Archive
    } else if has("camera") || has("cheese") {
        I::Camera
    } else if has("clock") || has("alarm") {
        I::Clock
    } else if has("libreoffice") || has("writer") || has("document") || has("evince") || has("text")
    {
        I::FileText
    } else if has("monitor") || has("mission") || has("activity") || has("process") {
        I::Activity
    } else if has("help") || has("manual") || has("book") {
        I::BookOpen
    } else if has("calculator") {
        I::Calculator
    } else {
        I::AppWindow
    }
}

/// Background / foreground tint for an app icon tile. These are identity
/// colours (brand-like tints) chosen to stay legible on light and dark.
fn tint_for(hint: &str, name: &str) -> Option<(Hsla, Hsla)> {
    let s = format!("{hint} {name}").to_lowercase();
    let has = |k: &str| s.contains(k);
    if has("firefox") {
        Some((hx(0xFF6B2C, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("terminal") || has("console") {
        Some((hx(0x30363D, 1.0), hx(0xE6EDF3, 1.0)))
    } else if has("nautilus") || has("files") {
        Some((hx(0xF6C445, 1.0), hx(0x4A3600, 1.0)))
    } else if has("chrom") || has("brave") || has("edge") || has("browser") {
        Some((hx(0x3B82F6, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("settings") || has("control-center") || has("tweaks") {
        Some((hx(0x4F8DF7, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("code") || has("vscodium") || has("zed") || has("cursor") || has("editor") {
        Some((hx(0x0B79C9, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("spotify") || has("music") || has("rhythmbox") {
        Some((hx(0x1DB954, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("vlc") || has("video") || has("mpv") || has("film") {
        Some((hx(0xE5484D, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("thunderbird") || has("mail") {
        Some((hx(0x2D7FF9, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("calc") {
        Some((hx(0x6B5CE7, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("calendar") {
        Some((hx(0xD64545, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("weather") {
        Some((hx(0x38A3E0, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("maps") {
        Some((hx(0x34A853, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("software") || has("store") || has("snap") {
        Some((hx(0xE95420, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("gimp")
        || has("inkscape")
        || has("blender")
        || has("image")
        || has("eog")
        || has("shotwell")
    {
        Some((hx(0x7C5CFF, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("steam") || has("game") {
        Some((hx(0x1B2838, 1.0), hx(0x66C0F4, 1.0)))
    } else if has("disk") || has("baobab") {
        Some((hx(0x5C6BC0, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("network") || has("wifi") || has("nm-") {
        Some((hx(0x0E8A8A, 1.0), hx(0xFFFFFF, 1.0)))
    } else if has("libreoffice") || has("writer") || has("document") || has("evince") {
        Some((hx(0xC43E1C, 1.0), hx(0xFFFFFF, 1.0)))
    } else {
        None
    }
}

/// A small rounded-square app icon (Lucide glyph on a tinted tile).
pub fn app_icon(hint: &str, name: &str, size: f32, pal: &Palette) -> Div {
    let glyph = icon_for_app(hint, name);
    let (bg, fg) = tint_for(hint, name).unwrap_or((pal.accent.opacity(0.14), pal.accent));
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(px(size))
        .rounded(px((size * 0.26).max(3.0)))
        .bg(bg)
        .child(icon(glyph, size * 0.58, fg))
}

/// A filled area sparkline drawn directly on the GPU canvas.
pub fn sparkline(
    data: Vec<f32>,
    color: Hsla,
    max: f32,
    baseline: Hsla,
    show_baseline: bool,
) -> impl IntoElement {
    let data = Rc::new(data);
    let max = max.max(1e-6);
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let ox = f32::from(bounds.origin.x);
            let oy = f32::from(bounds.origin.y);
            let w = f32::from(bounds.size.width);
            let h = f32::from(bounds.size.height);
            if w <= 1.0 || h <= 1.0 {
                return;
            }
            let clip = Bounds {
                origin: bounds.origin,
                size: bounds.size,
            };
            window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                if show_baseline {
                    window.paint_quad(PaintQuad {
                        bounds: Bounds::new(point(px(ox), px(oy + h - 1.0)), size(px(w), px(1.0))),
                        corner_radii: Corners::default(),
                        border_widths: Edges::default(),
                        border_color: transparent_black(),
                        background: baseline.into(),
                        border_style: BorderStyle::default(),
                    });
                }
                let n = data.len();
                if n < 2 {
                    return;
                }
                let x_at = |i: usize| ox + w * i as f32 / (n - 1) as f32;
                let y_at = |v: f32| oy + h - 1.5 - (h - 3.0) * (v / max).clamp(0.0, 1.0);

                // Filled area with a soft vertical gradient.
                let mut pb = PathBuilder::fill();
                pb.move_to(point(px(x_at(0)), px(oy + h)));
                for (i, v) in data.iter().enumerate() {
                    pb.line_to(point(px(x_at(i)), px(y_at(*v))));
                }
                pb.line_to(point(px(x_at(n - 1)), px(oy + h)));
                pb.close();
                if let Ok(path) = pb.build() {
                    window.paint_path(
                        path,
                        linear_gradient(
                            180.0,
                            linear_color_stop(color.opacity(0.40), 0.0),
                            linear_color_stop(color.opacity(0.04), 1.0),
                        ),
                    );
                }

                // Crisp top stroke.
                let mut ps = PathBuilder::stroke(px(1.4));
                for (i, v) in data.iter().enumerate() {
                    let p = point(px(x_at(i)), px(y_at(*v)));
                    if i == 0 {
                        ps.move_to(p);
                    } else {
                        ps.line_to(p);
                    }
                }
                if let Ok(path) = ps.build() {
                    window.paint_path(path, color);
                }
            });
        },
    )
    .size_full()
}

/// Data point for GPUI Kit's `AreaChart` used by the Performance page.
#[derive(Clone)]
pub struct GraphPoint {
    pub x: SharedString,
    pub y: f64,
}

pub fn graph_points(data: &[f32], scale: f64) -> Vec<GraphPoint> {
    data.iter()
        .enumerate()
        .map(|(i, v)| GraphPoint {
            x: format!("{i}").into(),
            y: *v as f64 * scale,
        })
        .collect()
}

/// Header block used at the top of most pages.
pub fn page_header(title: &str, subtitle: Option<String>, pal: &Palette) -> Div {
    v_flex()
        .gap_0p5()
        .child(
            div()
                .text_size(px(22.))
                .font_semibold()
                .text_color(pal.text)
                .child(title.to_string()),
        )
        .when_some(subtitle, |this, sub| {
            this.child(
                div()
                    .text_size(px(12.5))
                    .text_color(pal.text_secondary)
                    .child(sub),
            )
        })
}

/// A label/value stat used in the Performance detail grid.
pub fn stat_cell(label: &'static str, value: String, pal: &Palette) -> Div {
    v_flex()
        .gap_0p5()
        .child(
            div()
                .text_size(px(11.5))
                .text_color(pal.text_secondary)
                .child(label),
        )
        .child(
            div()
                .text_size(px(15.))
                .font_semibold()
                .text_color(pal.text)
                .child(value),
        )
}

/// Lay out stat cells in a two-column grid with a leading separator on each
/// row's second column.
pub fn stat_grid(items: Vec<(&'static str, String)>, pal: &Palette, cols: usize) -> Div {
    let cols = cols.max(1);
    let rows = items.len().div_ceil(cols);
    let mut grid = div().flex().flex_col().w_full();
    for r in 0..rows {
        let mut row = h_flex().items_start().w_full();
        for c in 0..cols {
            let idx = r * cols + c;
            if let Some((label, value)) = items.get(idx) {
                row = row.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .py_1p5()
                        .when(c > 0, |this| {
                            this.pl_4().border_l_1().border_color(pal.divider)
                        })
                        .child(stat_cell(label, value.clone(), pal)),
                );
            } else {
                row = row.child(div().flex_1());
            }
        }
        grid = grid.child(row.when(r + 1 < rows, |this| {
            this.border_b_1().border_color(pal.divider)
        }));
    }
    grid
}

/// A pill-shaped label ("CPU 12%") used in headers or legends.
pub fn legend_dot(color: Hsla, label: String, pal: &Palette) -> Div {
    h_flex()
        .gap_1p5()
        .items_center()
        .child(div().size(px(8.)).rounded_full().bg(color))
        .child(
            div()
                .text_size(px(12.))
                .text_color(pal.text_secondary)
                .child(label),
        )
}
