//! Settings page: appearance, sampling cadence, startup behavior and about.

use gpui_kit::assets::IconName as I;
use gpui_kit::component::{
    Sizable as _, StyledExt as _, button::Button, h_flex, switch::Switch, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::app::*;
use crate::settings::{SPEED_CHOICES, Settings};
use crate::theme::Palette;
use crate::ui::*;
use crate::util::*;

fn card(title: &'static str, pal: &Palette, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .w_full()
        .rounded(px(8.))
        .bg(pal.card)
        .border_1()
        .border_color(pal.border)
        .overflow_hidden()
        .child(
            div()
                .px_4()
                .py_3()
                .border_b_1()
                .border_color(pal.divider)
                .text_size(px(13.5))
                .font_semibold()
                .text_color(pal.text)
                .child(title),
        )
        .child(div().px_4().py_1().child(body))
}

fn setting_row(
    title: &'static str,
    desc: String,
    pal: &Palette,
    control: impl IntoElement,
) -> impl IntoElement {
    h_flex()
        .w_full()
        .justify_between()
        .items_center()
        .gap_4()
        .py_3()
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .gap_0p5()
                .child(
                    div()
                        .text_size(px(13.))
                        .font_medium()
                        .text_color(pal.text)
                        .child(title),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(pal.text_secondary)
                        .child(desc),
                ),
        )
        .child(control)
}

impl TaskManagerApp {
    pub fn settings_page(
        &mut self,
        pal: &Palette,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme_pref = self.settings.theme.clone();
        let speed = self.settings.speed_ms;
        let start_page = self.page_key_start();
        let confirm = self.settings.confirm_end_task;
        let compact = self.settings.compact_nav;

        // ---------- Appearance ----------
        let seg =
            |label: &'static str, pref: &'static str, pal: &Palette, cx: &mut Context<Self>| {
                let selected = theme_pref == pref;
                h_flex()
                    .id(format!("theme-seg-{pref}"))
                    .px_3()
                    .h(px(30.))
                    .items_center()
                    .justify_center()
                    .rounded(px(5.))
                    .cursor_pointer()
                    .border_1()
                    .border_color(if selected {
                        pal.accent
                    } else {
                        pal.control_border
                    })
                    .bg(if selected { pal.accent } else { pal.control_bg })
                    .text_size(px(12.5))
                    .font_medium()
                    .text_color(if selected { pal.on_accent } else { pal.text })
                    .when(!selected, |this| this.hover(|s| s.bg(pal.control_hover)))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_theme_pref(pref, window, cx);
                    }))
                    .child(label)
            };
        let appearance = h_flex()
            .gap_1()
            .p_1()
            .rounded(px(7.))
            .bg(pal.surface_alt)
            .border_1()
            .border_color(pal.border)
            .child(seg("Light", "light", pal, cx))
            .child(seg("Dark", "dark", pal, cx))
            .child(seg("System", "system", pal, cx));

        // ---------- Update speed ----------
        let speed_rows = v_flex().gap_1().py_1().children(SPEED_CHOICES.iter().map(
            |(label, ms)| {
                let selected = speed == *ms;
                let ms = *ms;
                let desc = match ms {
                    0 => "Freeze the live view. History and process lists stop updating until you resume.".to_string(),
                    500 => "Two samples per second. Best for watching short CPU spikes.".to_string(),
                    1000 => "Recommended. Matches the one-second cadence of Windows Task Manager.".to_string(),
                    _ => "One sample every four seconds. Uses the least CPU.".to_string(),
                };
                let pal = pal.clone();
                h_flex()
                    .id(("speed-row", ms as usize))
                    .w_full()
                    .gap_3()
                    .items_center()
                    .px_2()
                    .py_2p5()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .bg(if selected { pal.nav_selected } else { pal.card })
                    .hover(|s| s.bg(pal.row_hover))
                    .on_click(cx.listener(move |this, _, _, cx| this.set_speed(ms, cx)))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(18.))
                            .rounded_full()
                            .border_1()
                            .border_color(if selected { pal.accent } else { pal.border_strong })
                            .when(selected, |this| {
                                this.child(div().size(px(9.)).rounded_full().bg(pal.accent))
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_0p5()
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_medium()
                                    .text_color(pal.text)
                                    .child(*label),
                            )
                            .child(
                                div()
                                    .text_size(px(12.))
                                    .text_color(pal.text_secondary)
                                    .child(desc),
                            ),
                    )
            },
        ));

        // ---------- Startup page ----------
        let pages: [Page; 8] = [
            Page::Processes,
            Page::Performance,
            Page::AppHistory,
            Page::StartupApps,
            Page::Users,
            Page::Details,
            Page::Services,
            Page::Settings,
        ];
        let start_choices = h_flex()
            .gap_1p5()
            .flex_wrap()
            .children(pages.iter().map(|p| {
                let key = p.key();
                let selected = start_page == key;
                h_flex()
                    .id(format!("start-page-{key}"))
                    .px_2p5()
                    .h(px(28.))
                    .items_center()
                    .rounded(px(5.))
                    .border_1()
                    .border_color(if selected {
                        pal.accent
                    } else {
                        pal.control_border
                    })
                    .bg(if selected {
                        pal.nav_selected
                    } else {
                        pal.control_bg
                    })
                    .cursor_pointer()
                    .text_size(px(12.))
                    .font_medium()
                    .text_color(if selected { pal.accent } else { pal.text })
                    .hover(|s| s.bg(pal.control_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.settings.start_page = key.to_string();
                        this.settings.save();
                        cx.notify();
                    }))
                    .child(p.title())
            }));

        // ---------- Behavior ----------
        let confirm_switch = Switch::new("confirm-end-switch")
            .checked(confirm)
            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                this.settings.confirm_end_task = *checked;
                this.settings.save();
                cx.notify();
            }));
        let compact_switch = Switch::new("compact-nav-switch")
            .checked(compact)
            .on_change(cx.listener(|this, checked: &bool, _, cx| {
                this.settings.compact_nav = *checked;
                this.settings.save();
                this.nav_expanded = !*checked;
                cx.notify();
            }));

        let about = v_flex()
            .gap_2()
            .py_3()
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(pal.text_secondary)
                    .child(format!(
                        "Task Manager {} · GPUI Kit 1.0 · {} · kernel {}",
                        env!("CARGO_PKG_VERSION"),
                        self.snapshot.host.os_name,
                        self.snapshot.host.kernel
                    )),
            )
            .child(
                div()
                    .text_size(px(12.5))
                    .text_color(pal.text_secondary)
                    .child(format!(
                        "{} · {} · {} physical cores / {} logical · {} RAM",
                        self.snapshot.host.hostname,
                        self.snapshot.host.cpu_model,
                        self.snapshot.host.physical,
                        self.snapshot.host.logical,
                        format_bytes(self.snapshot.host.mem_total)
                    )),
            )
            .child(
                h_flex().gap_2().pt_1().child(
                    Button::new("settings-about")
                        .small()
                        .label("About Task Manager")
                        .icon(I::Info)
                        .on_click(cx.listener(|this, _, window, cx| this.show_about(window, cx))),
                ),
            );

        let body = v_flex()
            .gap_4()
            .w_full()
            .max_w(px(760.))
            .child(card(
                "Appearance",
                pal,
                setting_row(
                    "Theme",
                    "Light and dark follow the Windows 11 visual language. System matches your desktop's current appearance.".into(),
                    pal,
                    appearance,
                ),
            ))
            .child(card("Real-time update speed", pal, speed_rows))
            .child(card(
                "Startup page",
                pal,
                v_flex()
                    .gap_2()
                    .py_3()
                    .child(
                        div()
                            .text_size(px(12.))
                            .text_color(pal.text_secondary)
                            .child("The page Task Manager opens on next launch."),
                    )
                    .child(start_choices),
            ))
            .child(card(
                "Behavior",
                pal,
                v_flex()
                    .child(setting_row(
                        "Confirm before ending apps with several processes",
                        "Ask for confirmation when ending an app group that owns more than one process.".into(),
                        pal,
                        confirm_switch,
                    ))
                    .child(div().h(px(1.)).w_full().bg(pal.divider))
                    .child(setting_row(
                        "Start with the navigation rail collapsed",
                        "Open with the compact icon-only rail. You can toggle it any time from the menu button.".into(),
                        pal,
                        compact_switch,
                    )),
            ))
            .child(card("About", pal, about))
            .child(
                h_flex().justify_end().child(
                    Button::new("settings-reset")
                        .small()
                        .label("Reset settings")
                        .icon(I::RotateCcw)
                        .on_click(cx.listener(|this, _, window, cx| {
                            let defaults = Settings::default();
                            this.settings = defaults;
                            this.settings.save();
                            this.sampler.set_interval(this.settings.speed_ms);
                            this.nav_expanded = true;
                            this.set_theme_pref("system", window, cx);
                        })),
                ),
            );

        v_flex()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.settings_scroll)
            .px_6()
            .pt_5()
            .pb_8()
            .child(
                v_flex()
                    .gap_4()
                    .w_full()
                    .child(page_header(
                        "Settings",
                        Some("Tune how Task Manager samples and presents your system.".into()),
                        pal,
                    ))
                    .child(body),
            )
    }

    fn page_key_start(&self) -> &str {
        self.settings.start_page.as_str()
    }
}
