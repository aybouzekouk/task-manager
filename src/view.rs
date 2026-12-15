//! Window chrome: custom title bar, navigation rail, status bar and the
//! page dispatcher.

use gpui_kit::assets::IconName as I;
use gpui_kit::component::{
    Sizable as _, StyledExt as _, TitleBar, WindowExt as _,
    button::{Button, ButtonVariants as _},
    h_flex,
    input::Input,
    menu::{DropdownMenu as _, PopupMenu, PopupMenuItem},
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::app::{Page, TaskManagerApp};
use crate::theme::Palette;
use crate::ui::*;
use crate::util::*;

impl TaskManagerApp {
    pub fn view(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = Palette::global(cx).clone();
        let content = v_flex()
            .size_full()
            .rounded(px(8.))
            .bg(pal.surface)
            .border_1()
            .border_color(pal.border)
            .overflow_hidden()
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.page_content(window, cx)),
            )
            .child(self.status_bar(&pal));

        v_flex()
            .size_full()
            .bg(pal.window_bg)
            .text_color(pal.text)
            .track_focus(&self.focus_handle)
            .key_context("TaskManager")
            .on_action(cx.listener(Self::on_focus_search))
            .on_action(cx.listener(Self::on_refresh))
            .on_action(cx.listener(Self::on_end_task))
            .on_action(cx.listener(Self::on_next_page))
            .on_action(cx.listener(Self::on_prev_page))
            .on_action(cx.listener(Self::on_toggle_nav))
            .on_key_down(cx.listener(Self::on_root_key_down))
            .child(self.title_bar(window, cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .items_start()
                    .child(self.nav_rail(&pal, cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .h_full()
                            .pr_2()
                            .pb_2()
                            .pl_1()
                            .child(content),
                    ),
            )
    }

    fn title_bar(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let pal = Palette::global(cx).clone();
        let view = cx.entity().clone();

        // App mark: accent tile with an activity glyph.
        let mark = div()
            .flex()
            .items_center()
            .justify_center()
            .size(px(20.))
            .rounded(px(5.))
            .bg(pal.accent)
            .child(icon(I::Activity, 13., pal.on_accent));

        let left = h_flex().gap_2().items_center().child(mark).child(
            div()
                .text_size(px(12.5))
                .font_semibold()
                .text_color(pal.text)
                .child("Task Manager"),
        );

        let search = div().w(px(360.)).child(
            Input::new(&self.search)
                .small()
                .cleanable(true)
                .aria_label("Search processes and services"),
        );

        let more = Button::new("title-more")
            .ghost()
            .small()
            .icon(I::Ellipsis)
            .dropdown_menu(move |menu: PopupMenu, window, cx| {
                let v1 = view.clone();
                let v2 = view.clone();
                let v3 = view.clone();
                let v4 = view.clone();
                menu.accessibility_label("More options")
                    .item(
                        PopupMenuItem::new("Refresh now")
                            .icon(I::RefreshCw)
                            .on_click(window.listener_for(
                                &v1,
                                |this: &mut TaskManagerApp, _, window, cx| {
                                    this.on_refresh(&crate::app::RefreshNow, window, cx);
                                },
                            )),
                    )
                    .separator()
                    .item(PopupMenuItem::new("Settings").icon(I::Settings).on_click(
                        window.listener_for(&v2, |this: &mut TaskManagerApp, _, _, cx| {
                            this.goto_page(Page::Settings, cx);
                        }),
                    ))
                    .item(
                        PopupMenuItem::new("Keyboard shortcuts")
                            .icon(I::Keyboard)
                            .on_click(window.listener_for(
                                &v3,
                                |this: &mut TaskManagerApp, _, window, cx| {
                                    this.show_shortcuts(window, cx);
                                },
                            )),
                    )
                    .item(
                        PopupMenuItem::new("About Task Manager")
                            .icon(I::Info)
                            .on_click(window.listener_for(
                                &v4,
                                |this: &mut TaskManagerApp, _, window, cx| {
                                    this.show_about(window, cx);
                                },
                            )),
                    )
            });

        let right = h_flex().gap_1().items_center().pr_2().child(more);

        TitleBar::new()
            .bg(pal.window_bg)
            .border_color(pal.window_bg)
            .rounded_tl(px(8.))
            .rounded_tr(px(8.))
            .h(px(40.))
            .child(left)
            .child(search)
            .child(right)
    }

    fn nav_rail(&mut self, pal: &Palette, cx: &mut Context<Self>) -> Div {
        let expanded = self.nav_expanded;
        let width = if expanded {
            NAV_W_EXPANDED
        } else {
            NAV_W_COLLAPSED
        };

        let mut rail = v_flex()
            .w(px(width))
            .h_full()
            .flex_shrink_0()
            .px(px(6.))
            .pt_2()
            .pb_2()
            .gap_0p5()
            .child(self.nav_toggle(pal, cx));

        rail = rail.child(div().h(px(6.)));
        for page in Page::NAV {
            rail = rail.child(self.nav_item(page, pal, cx));
        }

        rail = rail.child(div().flex_1());
        rail = rail.child(self.nav_item(Page::Settings, pal, cx));
        rail = rail.child(self.nav_collapse_button(pal, cx));
        rail
    }

    fn nav_toggle(&self, pal: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.nav_expanded;
        h_flex()
            .id("nav-menu")
            .w_full()
            .h(px(36.))
            .px(px(9.))
            .gap_3()
            .items_center()
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|s| s.bg(pal.nav_hover))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_nav(cx)))
            .child(icon(I::Menu, 18., pal.text))
            .when(expanded, |this| {
                this.child(
                    div()
                        .text_size(px(11.5))
                        .text_color(pal.text_tertiary)
                        .child("Navigation"),
                )
            })
    }

    fn nav_item(&self, page: Page, pal: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.nav_expanded;
        let selected = self.page == page || (self.page == Page::Settings && page == Page::Settings);
        let fg = if selected {
            pal.accent
        } else {
            pal.text_secondary
        };
        let label_color = if selected {
            pal.text
        } else {
            pal.text_secondary
        };

        let mut item = h_flex()
            .id(format!("nav-{}", page.key()))
            .relative()
            .w_full()
            .h(px(36.))
            .px(px(9.))
            .gap_3()
            .items_center()
            .rounded(px(6.))
            .cursor_pointer()
            .when(selected, |this| this.bg(pal.nav_selected))
            .hover(|s| s.bg(pal.nav_hover))
            .on_click(cx.listener(move |this, _, _, cx| this.goto_page(page, cx)))
            .when(selected && expanded, |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(8.))
                        .bottom(px(8.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(pal.accent),
                )
            })
            .child(icon(page.icon(), 18., fg));
        if expanded {
            item = item.child(
                div()
                    .text_size(px(13.5))
                    .when(selected, |s| s.font_semibold())
                    .text_color(label_color)
                    .child(page.title()),
            );
        }
        item
    }

    fn nav_collapse_button(&self, pal: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let expanded = self.nav_expanded;
        h_flex()
            .id("nav-collapse")
            .w_full()
            .h(px(34.))
            .px(px(9.))
            .gap_3()
            .items_center()
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|s| s.bg(pal.nav_hover))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_nav(cx)))
            .child(icon(
                if expanded {
                    I::ChevronsLeft
                } else {
                    I::ChevronsRight
                },
                17.,
                pal.text_secondary,
            ))
            .when(expanded, |this| {
                this.child(
                    div()
                        .text_size(px(12.5))
                        .text_color(pal.text_secondary)
                        .child(if expanded {
                            "Fewer details"
                        } else {
                            "More details"
                        }),
                )
            })
    }

    fn status_bar(&self, pal: &Palette) -> impl IntoElement {
        let ov = &self.snapshot.overview;
        let sep = || div().w(px(1.)).h(px(12.)).bg(pal.border).mx_1();
        let stat = |label: &'static str, value: String| {
            h_flex()
                .gap_1()
                .items_center()
                .child(
                    div()
                        .text_color(pal.text_secondary)
                        .child(format!("{label}:")),
                )
                .child(div().text_color(pal.text).font_medium().child(value))
        };
        let interval = self.sampler.interval();
        let speed = match interval {
            0 => "Paused".to_string(),
            1..=750 => "High (0.5 s)".to_string(),
            751..=2000 => "Normal (1 s)".to_string(),
            s => format!("Low ({:.0} s)", s as f32 / 1000.0),
        };
        let paused = interval == 0;

        h_flex()
            .w_full()
            .h(px(30.))
            .flex_shrink_0()
            .px_4()
            .gap_1()
            .items_center()
            .border_t_1()
            .border_color(pal.divider)
            .bg(pal.surface_alt)
            .text_size(px(11.5))
            .child(stat("Processes", format_count(ov.processes as u64)))
            .child(sep())
            .child(stat("CPU", format_pct(ov.cpu_usage)))
            .child(sep())
            .child(stat("Memory", format_pct(ov.mem_pct)))
            .child(sep())
            .child(stat("Disk", format_pct(ov.disk_pct)))
            .child(sep())
            .child(stat("Network", format_net_rate(ov.net_rate)))
            .child(sep())
            .child(stat("GPU", format_pct(ov.gpu_pct)))
            .child(div().flex_1())
            .child(
                h_flex()
                    .gap_1p5()
                    .items_center()
                    .child(div().size(px(6.)).rounded_full().bg(if paused {
                        pal.text_tertiary
                    } else {
                        pal.success
                    }))
                    .child(
                        div()
                            .text_color(pal.text_secondary)
                            .child(format!("Real-time update: {speed}")),
                    ),
            )
    }

    fn page_content(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let pal = Palette::global(cx).clone();
        match self.page {
            Page::Processes => self.processes_page(&pal, window, cx).into_any_element(),
            Page::Performance => self.performance_page(&pal, window, cx).into_any_element(),
            Page::AppHistory => self.app_history_page(&pal, cx).into_any_element(),
            Page::StartupApps => self.startup_page(&pal, window, cx).into_any_element(),
            Page::Users => self.users_page(&pal, window, cx).into_any_element(),
            Page::Details => self.details_page(&pal, window, cx).into_any_element(),
            Page::Services => self.services_page(&pal, window, cx).into_any_element(),
            Page::Settings => self.settings_page(&pal, window, cx).into_any_element(),
        }
    }

    fn on_root_key_down(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let search_focused = self.search.read(cx).focus_handle(cx).is_focused(window);
        if search_focused {
            if event.keystroke.key == "escape" {
                self.search
                    .update(cx, |state, cx| state.set_value("", window, cx));
                if !self.search_query.is_empty() {
                    self.search_query.clear();
                    self.rebuild_lists();
                    cx.notify();
                }
                let handle = self.focus_handle.clone();
                window.focus(&handle, cx);
            }
            return;
        }
        match event.keystroke.key.as_str() {
            "up" => self.move_selection(-1, cx),
            "down" => self.move_selection(1, cx),
            "home" => {
                if !self.selected_targets().is_empty() || self.pv.selected.is_some() {
                    self.move_selection(-100000, cx)
                }
            }
            "end" => {
                if self.pv.selected.is_some()
                    || self.dv.selected.is_some()
                    || self.sv.selected.is_some()
                {
                    self.move_selection(100000, cx)
                }
            }
            "enter" => {
                // Enter toggles the selected app group on the Processes page.
                if self.page == Page::Processes {
                    if let Some(crate::app::ProcSel::App(key)) = self.pv.selected.clone() {
                        self.toggle_expand_app(&key, cx);
                    }
                }
            }
            "space" => {
                if self.page == Page::Processes {
                    if let Some(crate::app::ProcSel::App(key)) = self.pv.selected.clone() {
                        self.toggle_expand_app(&key, cx);
                    }
                }
            }
            _ => {}
        }
    }

    pub fn show_shortcuts(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        window.open_dialog(cx, move |dialog, _, cx| {
            let pal = Palette::global(cx).clone();
            let row = |keys: &'static str, desc: &'static str, pal: &Palette| {
                h_flex()
                    .justify_between()
                    .w_full()
                    .py_1()
                    .child(div().text_sm().child(desc))
                    .child(
                        div()
                            .px_2()
                            .py_0p5()
                            .rounded(px(4.))
                            .bg(pal.surface_alt)
                            .border_1()
                            .border_color(pal.border)
                            .text_xs()
                            .child(keys),
                    )
            };
            dialog
                .title("Keyboard shortcuts")
                .w(px(460.))
                .child(
                    v_flex()
                        .gap_1()
                        .child(row("Ctrl + F", "Search processes, apps and services", &pal))
                        .child(row("Esc", "Clear search and return focus", &pal))
                        .child(row("Up / Down", "Move the selection in list pages", &pal))
                        .child(row("Enter", "Expand or collapse the selected app", &pal))
                        .child(row("Delete", "End the selected task", &pal))
                        .child(row("Ctrl + Tab", "Next page", &pal))
                        .child(row("Ctrl + Shift + Tab", "Previous page", &pal))
                        .child(row("F5", "Refresh services and startup apps", &pal))
                        .child(row(
                            "Ctrl + B",
                            "Collapse or expand the navigation rail",
                            &pal,
                        )),
                )
                .footer(
                    h_flex().justify_end().w_full().child(
                        Button::new("shortcuts-close")
                            .primary()
                            .label("Close")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                )
        });
    }

    pub fn show_about(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let snap = self.snapshot.clone();
        window.open_dialog(cx, move |dialog, _, cx| {
            let pal = Palette::global(cx).clone();
            let snap = snap.clone();
            let row = |k: &'static str, v: String| {
                h_flex()
                    .justify_between()
                    .w_full()
                    .py_1()
                    .border_b_1()
                    .border_color(pal.divider)
                    .child(div().text_sm().text_color(pal.text_secondary).child(k))
                    .child(div().text_sm().font_medium().child(v))
            };
            dialog
                .title("About Task Manager")
                .w(px(500.))
                .child(
                    v_flex()
                        .gap_3()
                        .child(
                            h_flex()
                                .gap_3()
                                .items_center()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .size(px(44.))
                                        .rounded(px(10.))
                                        .bg(pal.accent)
                                        .child(icon(I::Activity, 26., pal.on_accent)),
                                )
                                .child(
                                    v_flex()
                                        .gap_0p5()
                                        .child(div().text_lg().font_semibold().child("Task Manager for Linux"))
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(pal.text_secondary)
                                                .child(format!("Version {} · Built with GPUI Kit 1.0 and GPUI", env!("CARGO_PKG_VERSION"))),
                                        ),
                                ),
                        )
                        .child(
                            v_flex()
                                .w_full()
                                .child(row("Host", snap.host.hostname.clone()))
                                .child(row("Operating system", snap.host.os_name.clone()))
                                .child(row("Kernel", snap.host.kernel.clone()))
                                .child(row("Processor", snap.host.cpu_model.clone()))
                                .child(row(
                                    "Memory",
                                    format!(
                                        "{} ({} physical cores, {} logical)",
                                        format_bytes(snap.host.mem_total),
                                        snap.host.physical,
                                        snap.host.logical
                                    ),
                                )),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(pal.text_secondary)
                                .child("A Windows 11 Task Manager–style system monitor. All readings come from /proc, /sys and systemd; no data leaves this machine."),
                        ),
                )
                .footer(
                    h_flex().justify_end().w_full().child(
                        Button::new("about-close")
                            .primary()
                            .label("Close")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    ),
                )
        });
    }
}
