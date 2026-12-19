//! Secondary list pages: App history, Startup apps, Users, Details and
//! Services. All of them are virtualized with GPUI Kit's `v_virtual_list`.

use gpui_kit::assets::IconName as I;
use gpui_kit::component::{
    Disableable as _, Sizable as _, StyledExt as _,
    button::Button,
    h_flex,
    menu::{ContextMenuExt as _, PopupMenu, PopupMenuItem},
    scroll::Scrollbar,
    v_flex, v_virtual_list,
};
use gpui_kit::prelude::*;
use gpui_kit::*;

use crate::app::*;
use crate::columns::{
    Column as _, ColumnDrag, ColumnTable, DetailColumn, ResizeDrag, ResizeOrigin, TABLE_PAD_LEFT,
    TABLE_PAD_RIGHT,
};
use crate::pages_processes::{ProcTarget, generic_proc_icon, proc_context_menu};
use crate::sys::actions;
use crate::theme::Palette;
use crate::ui::*;
use crate::util::*;

fn list_scrollbar<H: gpui_kit::component::scroll::ScrollbarHandle + Clone>(
    handle: &H,
    id: &'static str,
) -> impl IntoElement {
    div()
        .absolute()
        .top_0()
        .bottom_0()
        .right(px(2.))
        .w(px(11.))
        .child(Scrollbar::vertical(handle).id(id).viewport_from_layout())
}

fn dot(color: Hsla) -> Div {
    div().size(px(7.)).rounded_full().bg(color).flex_shrink_0()
}

fn detail_sort_key(col: DetailColumn) -> DetailsSort {
    match col {
        DetailColumn::Name => DetailsSort::Name,
        DetailColumn::Pid => DetailsSort::Pid,
        DetailColumn::Status => DetailsSort::Status,
        DetailColumn::User => DetailsSort::User,
        DetailColumn::Cpu => DetailsSort::Cpu,
        DetailColumn::Memory => DetailsSort::Memory,
        DetailColumn::Description => DetailsSort::Description,
        DetailColumn::Handles => DetailsSort::Handles,
        DetailColumn::Threads => DetailsSort::Threads,
        DetailColumn::Priority => DetailsSort::Priority,
    }
}

impl TaskManagerApp {
    fn detail_header_cell(
        &self,
        col: DetailColumn,
        width: Pixels,
        pal: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = col.key();
        let label = col.label();
        let sort_key = detail_sort_key(col);
        let active = self.dv.sort == sort_key;
        let label_color = if active { pal.text } else { pal.text_secondary };

        let mut cell = h_flex()
            .id(format!("detail-head-{key}"))
            .size_full()
            .items_center()
            .cursor_pointer()
            .hover(|s| s.text_color(pal.text))
            .on_click(cx.listener(move |this, _, _, cx| this.set_details_sort(sort_key, cx)))
            .on_drag(
                ColumnDrag {
                    table: ColumnTable::Details,
                    key: key.to_string(),
                    label: label.to_string(),
                    width,
                },
                |drag, _, _, cx| {
                    cx.stop_propagation();
                    cx.new(|_| drag.clone())
                },
            );

        if col.right_aligned() {
            cell = cell.justify_end().pr_2().gap_1();
        } else {
            cell = cell.pl_1().gap_1();
        }
        cell = cell.child(
            div()
                .text_size(px(12.))
                .font_medium()
                .text_color(label_color)
                .child(label),
        );
        if active {
            cell = cell.child(icon(
                if self.dv.desc {
                    I::ChevronDown
                } else {
                    I::ChevronUp
                },
                12.,
                pal.accent,
            ));
        }

        let check_cols: Vec<(String, &'static str, bool)> = self
            .detail_cols
            .order()
            .iter()
            .map(|c| {
                (
                    c.key().to_string(),
                    c.label(),
                    self.detail_cols.is_visible(*c),
                )
            })
            .collect();
        let view_cols = cx.entity().clone();
        let view_cm = cx.entity().clone();
        let view_all = cx.entity().clone();
        let key_cm = key.to_string();
        let cell = cell.context_menu(move |menu, window, _cx| {
            let mut menu = menu;
            for (col_key, col_label, visible) in &check_cols {
                let view = view_cols.clone();
                let col_key = col_key.clone();
                let visible = *visible;
                menu = menu.item(PopupMenuItem::new(*col_label).checked(visible).on_click(
                    window.listener_for(&view, move |this: &mut TaskManagerApp, _, _, cx| {
                        this.set_detail_column_visible(&col_key, !visible, cx);
                    }),
                ));
            }
            let view_cm = view_cm.clone();
            let view_all = view_all.clone();
            let key_cm = key_cm.clone();
            menu.separator()
                .item(
                    PopupMenuItem::new("Reset column width").on_click(window.listener_for(
                        &view_cm,
                        move |this: &mut TaskManagerApp, _, _, cx| {
                            this.reset_detail_column_width(&key_cm, cx)
                        },
                    )),
                )
                .item(PopupMenuItem::new("Reset all columns").on_click(
                    window.listener_for(&view_all, |this: &mut TaskManagerApp, _, _, cx| {
                        this.reset_detail_columns(cx)
                    }),
                ))
        });

        let group_id = format!("detail-resize-group-{key}");
        let key_origin = key.to_string();
        let handle = h_flex()
            .id(format!("detail-resize-{key}"))
            .group(group_id.clone())
            .absolute()
            .top_0()
            .bottom_0()
            .right(px(-3.5))
            .w(px(7.))
            .justify_center()
            .items_center()
            .occlude()
            .cursor_col_resize()
            .on_drag(ResizeDrag(ColumnTable::Details), |drag, _, _, cx| {
                cx.stop_propagation();
                cx.new(|_| *drag)
            })
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, e: &MouseDownEvent, _, cx| {
                    if e.click_count == 2 {
                        if this.detail_cols.reset_width(col) {
                            this.persist_detail_columns();
                        }
                        this.detail_resize = None;
                        cx.notify();
                        return;
                    }
                    this.detail_resize = Some(ResizeOrigin {
                        key: key_origin.clone(),
                        origin_x: e.position.x,
                        start_width: this.detail_cols.width_f32(col),
                    });
                }),
            )
            .on_drag_move(
                cx.listener(move |this, e: &DragMoveEvent<ResizeDrag>, _, cx| {
                    if e.drag(cx).0 != ColumnTable::Details {
                        return;
                    }
                    let Some(origin) = this.detail_resize.clone() else {
                        return;
                    };
                    let width =
                        origin.start_width + (e.event.position.x - origin.origin_x).as_f32();
                    if this.detail_cols.set_width_by_key(&origin.key, width) {
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_detail_resize(cx)),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.finish_detail_resize(cx)),
            )
            .child(
                div()
                    .w(px(1.))
                    .h(px(16.))
                    .rounded_full()
                    .bg(pal.border)
                    .group_hover(group_id, |s| s.bg(pal.accent)),
            );

        div()
            .relative()
            .w(width)
            .h_full()
            .flex_shrink_0()
            .child(cell)
            .child(handle)
            .into_any_element()
    }

    // ==================================================================
    // Details
    // ==================================================================

    pub fn details_page(
        &mut self,
        pal: &Palette,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let has_selection = !self.selected_targets().is_empty();
        let eff = self.selected_is_efficiency();
        let header = h_flex()
            .px_5()
            .pt_4()
            .pb_3()
            .items_center()
            .justify_between()
            .child(
                v_flex()
                    .gap_0p5()
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_semibold()
                            .text_color(pal.text)
                            .child("Details"),
                    )
                    .child(
                        div()
                            .text_size(px(12.5))
                            .text_color(pal.text_secondary)
                            .child(format!(
                                "{} processes · sort by clicking a column · double-click for properties",
                                self.dv.pids.len()
                            )),
                    ),
            )
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Button::new("details-run-task")
                            .small()
                            .label("Run new task")
                            .icon(I::Plus)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_run_task_dialog(window, cx)
                            })),
                    )
                    .child(
                        Button::new("details-end-task")
                            .small()
                            .label("End task")
                            .icon(I::X)
                            .disabled(!has_selection)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.end_selected(window, cx)
                            })),
                    )
                    .child(
                        Button::new("details-efficiency")
                            .small()
                            .label(if eff { "Efficiency mode: on" } else { "Efficiency mode" })
                            .icon(I::Leaf)
                            .disabled(!has_selection)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_efficiency_selected(window, cx)
                            })),
                    ),
            );

        let mut table_header = h_flex()
            .id("detail-table-header")
            .relative()
            .w_full()
            .h(px(32.))
            .flex_shrink_0()
            .items_center()
            .border_b_1()
            .border_color(pal.divider)
            .child(div().w(px(TABLE_PAD_LEFT)).flex_shrink_0())
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<ColumnDrag>, _, cx| {
                if e.drag(cx).table != ColumnTable::Details {
                    return;
                }
                let key = e.drag(cx).key.clone();
                let local_x = (e.event.position.x - e.bounds.left()).as_f32() - TABLE_PAD_LEFT;
                let gap = if e.bounds.contains(&e.event.position) {
                    this.detail_cols.reorder_gap(local_x, &key)
                } else {
                    None
                };
                if this.detail_col_gap != gap {
                    this.detail_col_gap = gap;
                    cx.notify();
                }
            }))
            .on_drop(cx.listener(|this, drag: &ColumnDrag, _, cx| {
                if drag.table != ColumnTable::Details {
                    return;
                }
                if let Some(gap) = this.detail_col_gap.take() {
                    if this.detail_cols.move_to_gap(&drag.key, gap) {
                        this.persist_detail_columns();
                    }
                    cx.notify();
                }
            }))
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.detail_col_gap.take().is_some() {
                        cx.notify();
                    }
                }),
            );

        for (col, width) in self.detail_cols.items() {
            table_header = table_header.child(self.detail_header_cell(col, width, pal, cx));
        }
        table_header = table_header.child(div().w(px(TABLE_PAD_RIGHT)).flex_shrink_0());
        if let Some(gap) = self.detail_col_gap.filter(|_| cx.has_active_drag()) {
            let x = TABLE_PAD_LEFT + self.detail_cols.gap_offset(gap);
            table_header = table_header.child(
                div()
                    .absolute()
                    .top(px(4.))
                    .bottom(px(4.))
                    .left(px(x - 1.5))
                    .w(px(3.))
                    .rounded_full()
                    .bg(pal.accent),
            );
        }

        let content_width = self.detail_cols.content_width();
        v_flex().size_full().child(header).child(
            div()
                .relative()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(
                    div()
                        .id("detail-table-scroll")
                        .size_full()
                        .overflow_x_scroll()
                        .restrict_scroll_to_axis()
                        .track_scroll(&self.detail_hscroll)
                        .child(
                            v_flex()
                                .h_full()
                                .w_full()
                                .min_w(px(content_width))
                                .flex_shrink_0()
                                .child(table_header)
                                .child(
                                    div().relative().flex_1().min_h_0().w_full().child(
                                        v_virtual_list(
                                            cx.entity().clone(),
                                            "details-list",
                                            self.dv.item_sizes.clone(),
                                            |this, range, _window, cx| {
                                                let pal = Palette::global(cx).clone();
                                                range
                                                    .map(|ix| this.render_detail_row(ix, &pal, cx))
                                                    .collect::<Vec<_>>()
                                            },
                                        )
                                        .track_scroll(&self.dv.scroll),
                                    ),
                                ),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(32.))
                        .bottom_0()
                        .right(px(2.))
                        .w(px(11.))
                        .child(
                            Scrollbar::vertical(&self.dv.scroll)
                                .id("details-scrollbar")
                                .viewport_from_layout(),
                        ),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(Scrollbar::width())
                        .child(
                            Scrollbar::horizontal(&self.detail_hscroll).id("details-hscrollbar"),
                        ),
                ),
        )
    }

    fn render_detail_row(
        &mut self,
        ix: usize,
        pal: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(&pid) = self.dv.pids.get(ix) else {
            return div().into_any_element();
        };
        let snap = self.snapshot.clone();
        let Some(p) = snap.process(pid).cloned() else {
            return div().into_any_element();
        };
        let view = cx.entity().clone();
        let detail_cols = self.detail_cols.items();
        let selected = self.dv.selected == Some(pid);
        let base = if selected {
            pal.row_selected
        } else {
            pal.surface
        };
        let max_cpu = snap
            .processes
            .iter()
            .map(|p| p.cpu_pct)
            .fold(0.0f32, f32::max)
            .max(0.01);
        let max_mem = snap
            .processes
            .iter()
            .map(|p| p.memory)
            .max()
            .unwrap_or(1)
            .max(1) as f32;
        let t_cpu = (p.cpu_pct / max_cpu).powf(0.75).clamp(0.0, 1.0);
        let t_mem = (p.memory as f32 / max_mem).powf(0.75).clamp(0.0, 1.0);
        let prio = actions::PriorityClass::from_nice(p.nice).label();
        let desc = if p.description.is_empty() {
            if p.kernel_thread {
                "Linux kernel thread".into()
            } else {
                "—".into()
            }
        } else {
            p.description.clone()
        };

        let target = ProcTarget {
            pids: vec![(pid, p.display_name.clone())],
            label: p.display_name.clone(),
            efficiency: p.efficiency,
            suspended: p.suspended,
            first_pid: pid,
            first_name: p.display_name.clone(),
            exe: p.exe.clone(),
            cmdline: p.cmdline.clone(),
            is_app_group: false,
        };

        let mut row = h_flex()
            .id(("details-row", pid))
            .relative()
            .w_full()
            .h(px(28.))
            .pl(px(TABLE_PAD_LEFT))
            .pr(px(TABLE_PAD_RIGHT))
            .items_center()
            .text_size(px(12.5))
            .bg(base)
            .when(!selected, |this| this.hover(|s| s.bg(pal.row_hover)))
            .cursor_pointer()
            .when(selected, |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(4.))
                        .bottom(px(4.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(pal.row_selected_bar),
                )
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.select_details(Some(pid), cx);
                let handle = this.focus_handle.clone();
                window.focus(&handle, cx);
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    if ev.click_count == 2 {
                        this.open_properties_dialog(pid, window, cx);
                    }
                }),
            );

        for &(col, width) in &detail_cols {
            let cell = match col {
                DetailColumn::Name => h_flex()
                    .w(width)
                    .min_w_0()
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .gap_2()
                    .overflow_hidden()
                    .child(generic_proc_icon(&p, p.group, pal))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(pal.text)
                            .child(p.display_name.clone()),
                    )
                    .into_any_element(),
                DetailColumn::Pid => h_flex()
                    .w(width)
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .pl_1()
                    .child(div().text_color(pal.text_secondary).child(pid.to_string()))
                    .into_any_element(),
                DetailColumn::Status => h_flex()
                    .w(width)
                    .min_w_0()
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .pl_1()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(if p.suspended {
                                pal.warning
                            } else {
                                pal.text_secondary
                            })
                            .child(p.status.clone()),
                    )
                    .into_any_element(),
                DetailColumn::User => h_flex()
                    .w(width)
                    .min_w_0()
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .pl_1()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(pal.text_secondary)
                            .child(p.user.clone()),
                    )
                    .into_any_element(),
                DetailColumn::Cpu => h_flex()
                    .w(width)
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .justify_end()
                    .pr_2()
                    .bg(pal.heat_bg(base, t_cpu))
                    .child(format_pct(p.cpu_pct))
                    .into_any_element(),
                DetailColumn::Memory => h_flex()
                    .w(width)
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .justify_end()
                    .pr_2()
                    .bg(pal.heat_bg(base, t_mem))
                    .child(format_memory(p.memory))
                    .into_any_element(),
                DetailColumn::Description => h_flex()
                    .w(width)
                    .min_w_0()
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .pl_1()
                    .overflow_hidden()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(pal.text_secondary)
                            .child(desc.clone()),
                    )
                    .into_any_element(),
                DetailColumn::Handles => h_flex()
                    .w(width)
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .justify_end()
                    .pr_2()
                    .child(
                        div()
                            .text_color(pal.text_secondary)
                            .child(p.handles.to_string()),
                    )
                    .into_any_element(),
                DetailColumn::Threads => h_flex()
                    .w(width)
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .justify_end()
                    .pr_2()
                    .child(
                        div()
                            .text_color(pal.text_secondary)
                            .child(p.threads.to_string()),
                    )
                    .into_any_element(),
                DetailColumn::Priority => h_flex()
                    .w(width)
                    .min_w_0()
                    .h_full()
                    .flex_shrink_0()
                    .items_center()
                    .pl_2()
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_color(pal.text_secondary)
                            .child(prio.to_string()),
                    )
                    .into_any_element(),
            };
            row = row.child(cell);
        }

        let view_cm = view.clone();
        let target_cm = target.clone();
        row.on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, _, _, cx| {
                this.select_details(Some(pid), cx);
            }),
        )
        .context_menu(move |menu, window, cx| {
            details_context_menu(menu, target_cm.clone(), view_cm.clone(), window, cx)
        })
        .into_any_element()
    }

    // ==================================================================
    // App history
    // ==================================================================

    pub fn app_history_page(&mut self, pal: &Palette, cx: &mut Context<Self>) -> impl IntoElement {
        let header = h_flex().px_5().pt_4().pb_3().items_center().justify_between().child(
            page_header(
                "App history",
                Some("CPU time used by apps since Task Manager started. Network usage is not attributable per app on Linux.".into()),
                pal,
            ),
        );
        let th = |label: &'static str, w: Option<Pixels>, flex: bool| {
            let mut c = h_flex().h_full().items_center();
            if let Some(w) = w {
                c = c.w(w).justify_end().pr_2();
            }
            if flex {
                c = c.flex_1().min_w_0().pl_1();
            }
            c.child(
                div()
                    .text_size(px(12.))
                    .font_medium()
                    .text_color(pal.text_secondary)
                    .child(label),
            )
        };
        let table_header = h_flex()
            .w_full()
            .h(px(32.))
            .px_5()
            .pr_7()
            .items_center()
            .border_b_1()
            .border_color(pal.divider)
            .child(th("Name", None, true))
            .child(th("CPU time", Some(px(104.)), false))
            .child(th("CPU now", Some(px(76.)), false))
            .child(th("Memory", Some(px(96.)), false))
            .child(th("Processes", Some(px(86.)), false))
            .child(th("Tracked for", Some(px(96.)), false));

        v_flex()
            .size_full()
            .child(header)
            .child(table_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .when(self.av.rows.is_empty(), |this| {
                        this.child(
                            v_flex()
                                .size_full()
                                .items_center()
                                .justify_center()
                                .gap_2()
                                .child(icon(I::RotateCcw, 28., pal.text_tertiary))
                                .child(
                                    div()
                                        .text_size(px(14.))
                                        .font_medium()
                                        .child("No app history to show yet"),
                                )
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(pal.text_secondary)
                                        .child("Apps appear here once they start using CPU while Task Manager is running."),
                                ),
                        )
                    })
                    .when(!self.av.rows.is_empty(), |this| {
                        this.child(
                            v_virtual_list(
                                cx.entity().clone(),
                                "history-list",
                                self.av.item_sizes.clone(),
                                |this, range, _window, cx| {
                                    let pal = Palette::global(cx).clone();
                                    range
                                        .map(|ix| this.render_history_row(ix, &pal, cx))
                                        .collect::<Vec<_>>()
                                },
                            )
                            .track_scroll(&self.av.scroll),
                        )
                        .child(list_scrollbar(&self.av.scroll, "history-scrollbar"))
                    }),
            )
    }

    fn render_history_row(
        &mut self,
        ix: usize,
        pal: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(e) = self.av.rows.get(ix).cloned() else {
            return div().into_any_element();
        };
        let selected = self.av.selected.as_deref() == Some(e.key.as_str());
        let base = if selected {
            pal.row_selected
        } else {
            pal.surface
        };
        h_flex()
            .id(format!("history-row-{}", e.key))
            .w_full()
            .h(px(36.))
            .px_5()
            .pr_7()
            .items_center()
            .bg(base)
            .when(!selected, |this| this.hover(|s| s.bg(pal.row_hover)))
            .cursor_pointer()
            .text_size(px(12.5))
            .on_click(cx.listener({
                let key = e.key.clone();
                move |this, _, _, cx| {
                    this.av.selected = Some(key.clone());
                    cx.notify();
                }
            }))
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .child(app_icon(&e.icon_hint, &e.name, 20., pal))
                    .child(div().truncate().font_medium().child(e.name.clone())),
            )
            .child(
                div()
                    .w(px(104.))
                    .text_right()
                    .pr_2()
                    .child(format_cpu_time(e.cpu_time_secs)),
            )
            .child(
                div()
                    .w(px(76.))
                    .text_right()
                    .pr_2()
                    .text_color(if e.current_cpu > 0.0 {
                        pal.text
                    } else {
                        pal.text_tertiary
                    })
                    .child(format_pct(e.current_cpu)),
            )
            .child(div().w(px(96.)).text_right().pr_2().child(if e.memory > 0 {
                format_memory(e.memory)
            } else {
                "—".into()
            }))
            .child(
                div()
                    .w(px(86.))
                    .text_right()
                    .pr_2()
                    .child(e.processes.to_string()),
            )
            .child(
                div()
                    .w(px(96.))
                    .text_right()
                    .pr_2()
                    .text_color(pal.text_secondary)
                    .child(format_cpu_time(e.first_seen as f64)),
            )
            .into_any_element()
    }

    // ==================================================================
    // Startup apps
    // ==================================================================

    pub fn startup_page(
        &mut self,
        pal: &Palette,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self
            .stv
            .selected
            .as_ref()
            .and_then(|id| self.stv.rows.iter().find(|a| &a.id == id).cloned());
        let enabled_count = self.stv.rows.iter().filter(|a| a.enabled).count();
        let header = h_flex()
            .px_5()
            .pt_4()
            .pb_3()
            .items_center()
            .justify_between()
            .child(page_header(
                "Startup apps",
                Some(format!(
                    "{} apps start automatically when you sign in ({} enabled). Toggling writes an XDG autostart override in ~/.config/autostart.",
                    self.stv.rows.len(),
                    enabled_count
                )),
                pal,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .when_some(selected.clone(), |this, app| {
                        let id = app.id.clone();
                        let enable = !app.enabled;
                        this.child(
                            Button::new("startup-toggle")
                                .small()
                                .label(if enable { "Enable" } else { "Disable" })
                                .icon(if enable { I::CircleCheck } else { I::Ban })
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.set_startup_enabled(&id, enable, window, cx);
                                })),
                        )
                    })
                    .child(
                        Button::new("startup-refresh")
                            .small()
                            .label("Refresh")
                            .icon(I::RefreshCw)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.sampler.request_startup_refresh();
                                this.refresh_lists(cx);
                            })),
                    ),
            );

        let th = |label: &'static str, w: Option<Pixels>, flex: bool| {
            let mut c = h_flex().h_full().items_center();
            if let Some(w) = w {
                c = c.w(w).pl_1();
            }
            if flex {
                c = c.flex_1().min_w_0().pl_1();
            }
            c.child(
                div()
                    .text_size(px(12.))
                    .font_medium()
                    .text_color(pal.text_secondary)
                    .child(label),
            )
        };
        let table_header = h_flex()
            .w_full()
            .h(px(32.))
            .px_5()
            .pr_7()
            .items_center()
            .border_b_1()
            .border_color(pal.divider)
            .child(th("Name", None, true))
            .child(th("Publisher", Some(px(112.)), false))
            .child(th("Status", Some(px(86.)), false))
            .child(th("Startup impact", Some(px(110.)), false))
            .child(th("Startup type", Some(px(128.)), false))
            .child(th("Command", None, true));

        v_flex()
            .size_full()
            .child(header)
            .child(table_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        v_virtual_list(
                            cx.entity().clone(),
                            "startup-list",
                            self.stv.item_sizes.clone(),
                            |this, range, _window, cx| {
                                let pal = Palette::global(cx).clone();
                                range
                                    .map(|ix| this.render_startup_row(ix, &pal, cx))
                                    .collect::<Vec<_>>()
                            },
                        )
                        .track_scroll(&self.stv.scroll),
                    )
                    .child(list_scrollbar(&self.stv.scroll, "startup-scrollbar")),
            )
    }

    fn render_startup_row(
        &mut self,
        ix: usize,
        pal: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(app) = self.stv.rows.get(ix).cloned() else {
            return div().into_any_element();
        };
        let selected = self.stv.selected.as_deref() == Some(app.id.as_str());
        let base = if selected {
            pal.row_selected
        } else {
            pal.surface
        };
        let impact_color = match app.impact.as_str() {
            "High" => pal.danger,
            "Medium" => pal.warning,
            _ => pal.success,
        };
        let view = cx.entity().clone();
        let id_click = app.id.clone();
        let id_cm = app.id.clone();
        let enabled = app.enabled;
        let path = app.path.clone();
        let view_cm = view.clone();
        let icon_hint = app.icon_hint.clone();
        let name = app.name.clone();
        let id_for_toggle = app.id.clone();

        h_flex()
            .id(format!("startup-row-{}", app.id))
            .relative()
            .w_full()
            .h(px(40.))
            .px_5()
            .pr_7()
            .items_center()
            .text_size(px(12.5))
            .bg(base)
            .when(!selected, |this| this.hover(|s| s.bg(pal.row_hover)))
            .cursor_pointer()
            .when(selected, |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(7.))
                        .bottom(px(7.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(pal.row_selected_bar),
                )
            })
            .on_click(cx.listener(move |this, _, _, cx| {
                this.stv.selected = Some(id_click.clone());
                cx.notify();
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    if ev.click_count == 2 {
                        this.set_startup_enabled(&id_for_toggle, !enabled, window, cx);
                    }
                }),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .child(app_icon(&icon_hint, &name, 22., pal))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_medium()
                            .child(app.name.clone()),
                    ),
            )
            .child(
                div()
                    .w(px(112.))
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(app.publisher.clone()),
            )
            .child(
                h_flex()
                    .w(px(86.))
                    .pl_1()
                    .gap_1p5()
                    .items_center()
                    .child(dot(if app.enabled {
                        pal.success
                    } else {
                        pal.text_tertiary
                    }))
                    .child(
                        div()
                            .text_color(if app.enabled {
                                pal.text
                            } else {
                                pal.text_secondary
                            })
                            .child(if app.enabled { "Enabled" } else { "Disabled" }),
                    ),
            )
            .child(
                h_flex()
                    .w(px(110.))
                    .pl_1()
                    .gap_1p5()
                    .items_center()
                    .child(dot(impact_color))
                    .child(
                        div()
                            .text_color(pal.text_secondary)
                            .child(app.impact.clone()),
                    ),
            )
            .child(
                div()
                    .w(px(128.))
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(app.startup_type.clone()),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(app.command.clone()),
            )
            .context_menu(move |menu, window, _cx| {
                let v_t = view_cm.clone();
                let v_l = view_cm.clone();
                let id_t = id_cm.clone();
                let path = path.clone();
                menu.accessibility_label("Startup app actions")
                    .item(
                        PopupMenuItem::new(if enabled { "Disable" } else { "Enable" })
                            .icon(if enabled { I::Ban } else { I::CircleCheck })
                            .on_click(window.listener_for(
                                &v_t,
                                move |this: &mut TaskManagerApp, _, window, cx| {
                                    this.set_startup_enabled(&id_t.clone(), !enabled, window, cx);
                                },
                            )),
                    )
                    .item(
                        PopupMenuItem::new("Open file location")
                            .icon(I::FolderOpen)
                            .on_click(window.listener_for(&v_l, move |_, _, _, _| {
                                if let Some(dir) = std::path::Path::new(&path).parent() {
                                    let _ = actions::open_url(&dir.to_string_lossy());
                                }
                            })),
                    )
            })
            .into_any_element()
    }

    // ==================================================================
    // Users
    // ==================================================================

    pub fn users_page(
        &mut self,
        pal: &Palette,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let has_selection = !self.selected_targets().is_empty();
        let header = h_flex()
            .px_5()
            .pt_4()
            .pb_3()
            .items_center()
            .justify_between()
            .child(page_header(
                "Users",
                Some("Signed-in users and the resources their processes consume. Expand a user to see its processes.".into()),
                pal,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(
                        Button::new("users-end-task")
                            .small()
                            .label("End task")
                            .icon(I::X)
                            .disabled(!has_selection)
                            .on_click(cx.listener(|this, _, window, cx| this.end_selected(window, cx))),
                    )
                    .child(
                        Button::new("users-run-task")
                            .small()
                            .label("Run new task")
                            .icon(I::Plus)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_run_task_dialog(window, cx)
                            })),
                    ),
            );

        let th = |label: &'static str, w: Option<Pixels>, flex: bool, right: bool| {
            let mut c = h_flex().h_full().items_center();
            if let Some(w) = w {
                c = c.w(w).pl_1();
                if right {
                    c = c.justify_end().pr_2();
                }
            }
            if flex {
                c = c.flex_1().min_w_0().pl_1();
            }
            c.child(
                div()
                    .text_size(px(12.))
                    .font_medium()
                    .text_color(pal.text_secondary)
                    .child(label),
            )
        };
        let table_header = h_flex()
            .w_full()
            .h(px(32.))
            .px_5()
            .pr_7()
            .items_center()
            .border_b_1()
            .border_color(pal.divider)
            .child(th("User", None, true, false))
            .child(th("Status", Some(px(86.)), false, false))
            .child(th("Processes", Some(px(86.)), false, true))
            .child(th("CPU", Some(px(64.)), false, true))
            .child(th("Memory", Some(px(98.)), false, true))
            .child(th("Disk", Some(px(98.)), false, true));

        v_flex()
            .size_full()
            .child(header)
            .child(table_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        v_virtual_list(
                            cx.entity().clone(),
                            "users-list",
                            self.uv.item_sizes.clone(),
                            |this, range, _window, cx| {
                                let pal = Palette::global(cx).clone();
                                range
                                    .map(|ix| this.render_user_row(ix, &pal, cx))
                                    .collect::<Vec<_>>()
                            },
                        )
                        .track_scroll(&self.uv.scroll),
                    )
                    .child(list_scrollbar(&self.uv.scroll, "users-scrollbar")),
            )
    }

    fn render_user_row(&mut self, ix: usize, pal: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let Some(row) = self.uv.rows.get(ix).cloned() else {
            return div().into_any_element();
        };
        let snap = self.snapshot.clone();
        let view = cx.entity().clone();
        match row {
            UserRow::User { uid, count } => {
                let Some(u) = snap.users.iter().find(|u| u.uid == uid).cloned() else {
                    return div().into_any_element();
                };
                let expanded = self.uv.expanded.contains(&uid);
                let max_cpu = snap
                    .users
                    .iter()
                    .map(|u| u.cpu_pct)
                    .fold(0.0f32, f32::max)
                    .max(0.01);
                let max_mem = snap
                    .users
                    .iter()
                    .map(|u| u.memory)
                    .max()
                    .unwrap_or(1)
                    .max(1) as f32;
                let base = pal.surface;
                let display = if u.full_name.is_empty() {
                    u.name.clone()
                } else {
                    format!("{} ({})", u.full_name, u.name)
                };
                h_flex()
                    .id(("user-row", uid))
                    .w_full()
                    .h(px(42.))
                    .px_5()
                    .pr_7()
                    .items_center()
                    .text_size(px(12.5))
                    .bg(base)
                    .hover(|s| s.bg(pal.row_hover))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.uv.expanded.remove(&uid) {
                            this.uv.expanded.insert(uid);
                        }
                        this.uv.selected = None;
                        this.rebuild_users_rows();
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .child(icon(
                                if expanded {
                                    I::ChevronDown
                                } else {
                                    I::ChevronRight
                                },
                                15.,
                                pal.text_secondary,
                            ))
                            .child(
                                div()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .size(px(26.))
                                    .rounded_full()
                                    .bg(pal.accent.opacity(0.16))
                                    .child(icon(I::User, 15., pal.accent)),
                            )
                            .child(div().min_w_0().truncate().font_medium().child(display))
                            .when(u.is_admin, |this| {
                                this.child(
                                    div()
                                        .flex_shrink_0()
                                        .px_1p5()
                                        .py_0p5()
                                        .rounded(px(4.))
                                        .bg(pal.surface_alt)
                                        .border_1()
                                        .border_color(pal.border)
                                        .text_size(px(10.5))
                                        .text_color(pal.text_secondary)
                                        .child("Administrator"),
                                )
                            })
                            .when(u.is_current, |this| {
                                this.child(
                                    div()
                                        .flex_shrink_0()
                                        .text_size(px(11.5))
                                        .text_color(pal.accent)
                                        .child("This user"),
                                )
                            }),
                    )
                    .child(
                        h_flex()
                            .w(px(86.))
                            .pl_1()
                            .gap_1p5()
                            .items_center()
                            .child(dot(pal.success))
                            .child(u.status.clone()),
                    )
                    .child(
                        div()
                            .w(px(86.))
                            .text_right()
                            .pr_2()
                            .child(count.to_string()),
                    )
                    .child(
                        h_flex()
                            .w(px(64.))
                            .h_full()
                            .items_center()
                            .justify_end()
                            .pr_2()
                            .bg(pal.heat_bg(base, (u.cpu_pct / max_cpu).powf(0.75).clamp(0.0, 1.0)))
                            .child(format_pct(u.cpu_pct)),
                    )
                    .child(
                        h_flex()
                            .w(px(98.))
                            .h_full()
                            .items_center()
                            .justify_end()
                            .pr_2()
                            .bg(pal.heat_bg(
                                base,
                                (u.memory as f32 / max_mem).powf(0.75).clamp(0.0, 1.0),
                            ))
                            .child(format_memory(u.memory)),
                    )
                    .child(
                        div()
                            .w(px(98.))
                            .text_right()
                            .pr_2()
                            .text_color(if u.disk_rate > 0.0 {
                                pal.text
                            } else {
                                pal.text_tertiary
                            })
                            .child(if u.disk_rate > 0.0 {
                                format_rate(u.disk_rate)
                            } else {
                                "0 MB/s".into()
                            }),
                    )
                    .into_any_element()
            }
            UserRow::Process { pid } => {
                let Some(p) = snap.process(pid).cloned() else {
                    return div().into_any_element();
                };
                let selected = self.uv.selected == Some(ProcSel::Pid(pid));
                let base = if selected {
                    pal.row_selected
                } else {
                    pal.surface
                };
                let target = ProcTarget {
                    pids: vec![(pid, p.display_name.clone())],
                    label: p.display_name.clone(),
                    efficiency: p.efficiency,
                    suspended: p.suspended,
                    first_pid: pid,
                    first_name: p.display_name.clone(),
                    exe: p.exe.clone(),
                    cmdline: p.cmdline.clone(),
                    is_app_group: false,
                };
                let view_cm = view.clone();
                h_flex()
                    .id(("user-proc", pid))
                    .relative()
                    .w_full()
                    .h(px(32.))
                    .px_5()
                    .pr_7()
                    .items_center()
                    .text_size(px(12.5))
                    .bg(base)
                    .when(!selected, |this| this.hover(|s| s.bg(pal.row_hover)))
                    .cursor_pointer()
                    .when(selected, |this| {
                        this.child(
                            div()
                                .absolute()
                                .left(px(0.))
                                .top(px(5.))
                                .bottom(px(5.))
                                .w(px(3.))
                                .rounded_full()
                                .bg(pal.row_selected_bar),
                        )
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.uv.selected = Some(ProcSel::Pid(pid));
                        cx.notify();
                    }))
                    .child(
                        h_flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap_2()
                            .pl(px(30.))
                            .child(icon(I::CornerDownRight, 13., pal.text_tertiary))
                            .child(generic_proc_icon(&p, p.group, pal))
                            .child(div().min_w_0().truncate().child(p.display_name.clone())),
                    )
                    .child(
                        div()
                            .w(px(86.))
                            .pl_1()
                            .text_color(pal.text_secondary)
                            .child(p.status.clone()),
                    )
                    .child(div().w(px(86.)))
                    .child(
                        div()
                            .w(px(64.))
                            .text_right()
                            .pr_2()
                            .child(format_pct(p.cpu_pct)),
                    )
                    .child(
                        div()
                            .w(px(98.))
                            .text_right()
                            .pr_2()
                            .child(format_memory(p.memory)),
                    )
                    .child(
                        div()
                            .w(px(98.))
                            .text_right()
                            .pr_2()
                            .text_color(pal.text_tertiary)
                            .child("—"),
                    )
                    .context_menu(move |menu, window, cx| {
                        proc_context_menu(menu, target.clone(), view_cm.clone(), window, cx)
                    })
                    .into_any_element()
            }
        }
    }

    // ==================================================================
    // Services
    // ==================================================================

    pub fn services_page(
        &mut self,
        pal: &Palette,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let selected = self
            .sv
            .selected
            .as_ref()
            .and_then(|name| self.sv.rows.iter().find(|s| &s.name == name).cloned());
        let running = selected
            .as_ref()
            .map(|s| s.status == "Running")
            .unwrap_or(false);
        let has_sel = selected.is_some();
        let pending = self.sv.pending.is_some();
        let running_count = self
            .sv
            .rows
            .iter()
            .filter(|s| s.status == "Running")
            .count();

        let header = h_flex()
            .px_5()
            .pt_4()
            .pb_3()
            .items_center()
            .justify_between()
            .child(page_header(
                "Services",
                Some(format!(
                    "{} systemd services, {} running. Start, stop and restart through systemd (polkit may ask for authentication).",
                    self.sv.rows.len(),
                    running_count
                )),
                pal,
            ))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .when(pending, |this| {
                        this.child(
                            div()
                                .text_size(px(12.))
                                .text_color(pal.text_secondary)
                                .child("Waiting for systemd…"),
                        )
                    })
                    .child(
                        Button::new("svc-start")
                            .small()
                            .label("Start")
                            .icon(I::Play)
                            .disabled(!has_sel || running || pending)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(unit) = this.sv.selected.clone() {
                                    this.run_service_action(unit, "start", window, cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("svc-stop")
                            .small()
                            .label("Stop")
                            .icon(I::Square)
                            .disabled(!has_sel || !running || pending)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(unit) = this.sv.selected.clone() {
                                    this.run_service_action(unit, "stop", window, cx);
                                }
                            })),
                    )
                    .child(
                        Button::new("svc-restart")
                            .small()
                            .label("Restart")
                            .icon(I::RotateCcw)
                            .disabled(!has_sel || pending)
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(unit) = this.sv.selected.clone() {
                                    this.run_service_action(unit, "restart", window, cx);
                                }
                            })),
                    ),
            );

        let th = |label: &'static str, w: Option<Pixels>, flex: f32| {
            let mut c = h_flex().h_full().items_center().pl_1();
            if let Some(w) = w {
                c = c.w(w);
            }
            if flex > 0.0 {
                c = c.flex_grow(flex).flex_basis(px(0.)).min_w_0();
            }
            c.child(
                div()
                    .text_size(px(12.))
                    .font_medium()
                    .text_color(pal.text_secondary)
                    .child(label),
            )
        };
        let table_header = h_flex()
            .w_full()
            .h(px(32.))
            .px_5()
            .pr_7()
            .items_center()
            .border_b_1()
            .border_color(pal.divider)
            .child(th("Name", None, 1.5))
            .child(th("PID", Some(px(64.)), 0.0))
            .child(th("Description", None, 1.8))
            .child(th("Status", Some(px(86.)), 0.0))
            .child(th("Group", Some(px(84.)), 0.0))
            .child(th("Startup type", Some(px(104.)), 0.0))
            .child(th("Log on as", Some(px(96.)), 0.0));

        v_flex()
            .size_full()
            .child(header)
            .child(table_header)
            .child(
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        v_virtual_list(
                            cx.entity().clone(),
                            "services-list",
                            self.sv.item_sizes.clone(),
                            |this, range, _window, cx| {
                                let pal = Palette::global(cx).clone();
                                range
                                    .map(|ix| this.render_service_row(ix, &pal, cx))
                                    .collect::<Vec<_>>()
                            },
                        )
                        .track_scroll(&self.sv.scroll),
                    )
                    .child(list_scrollbar(&self.sv.scroll, "services-scrollbar")),
            )
    }

    fn render_service_row(
        &mut self,
        ix: usize,
        pal: &Palette,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(s) = self.sv.rows.get(ix).cloned() else {
            return div().into_any_element();
        };
        let selected = self.sv.selected.as_deref() == Some(s.name.as_str());
        let base = if selected {
            pal.row_selected
        } else {
            pal.surface
        };
        let is_running = s.status == "Running";
        let view = cx.entity().clone();
        let unit = s.name.clone();
        let running_cm = is_running;

        h_flex()
            .id(format!("service-row-{}", s.name))
            .relative()
            .w_full()
            .h(px(34.))
            .px_5()
            .pr_7()
            .items_center()
            .text_size(px(12.5))
            .bg(base)
            .when(!selected, |this| this.hover(|s| s.bg(pal.row_hover)))
            .cursor_pointer()
            .when(selected, |this| {
                this.child(
                    div()
                        .absolute()
                        .left(px(0.))
                        .top(px(6.))
                        .bottom(px(6.))
                        .w(px(3.))
                        .rounded_full()
                        .bg(pal.row_selected_bar),
                )
            })
            .on_click(cx.listener({
                let unit = unit.clone();
                move |this, _, _, cx| {
                    this.sv.selected = Some(unit.clone());
                    cx.notify();
                }
            }))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener({
                    let unit = unit.clone();
                    move |this, ev: &MouseDownEvent, window, cx| {
                        if ev.click_count == 2 {
                            let action = if running_cm { "stop" } else { "start" };
                            this.run_service_action(unit.clone(), action, window, cx);
                        }
                    }
                }),
            )
            .child(
                h_flex()
                    .flex_grow(1.5)
                    .flex_basis(px(0.))
                    .min_w_0()
                    .items_center()
                    .gap_2()
                    .pl_1()
                    .child(icon(
                        if is_running {
                            I::CirclePlay
                        } else {
                            I::CircleStop
                        },
                        15.,
                        if is_running {
                            pal.success
                        } else {
                            pal.text_tertiary
                        },
                    ))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_medium()
                            .child(s.name.clone()),
                    ),
            )
            .child(
                div()
                    .w(px(64.))
                    .pl_1()
                    .text_color(if s.pid > 0 {
                        pal.text_secondary
                    } else {
                        pal.text_tertiary
                    })
                    .child(if s.pid > 0 {
                        s.pid.to_string()
                    } else {
                        "—".into()
                    }),
            )
            .child(
                div()
                    .flex_grow(1.8)
                    .flex_basis(px(0.))
                    .min_w_0()
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(s.description.clone()),
            )
            .child(
                div()
                    .w(px(86.))
                    .pl_1()
                    .text_color(if is_running {
                        pal.success
                    } else {
                        pal.text_secondary
                    })
                    .child(s.status.clone()),
            )
            .child(
                div()
                    .w(px(84.))
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(s.group.clone()),
            )
            .child(
                div()
                    .w(px(104.))
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(s.startup_type.clone()),
            )
            .child(
                div()
                    .w(px(96.))
                    .pl_1()
                    .truncate()
                    .text_color(pal.text_secondary)
                    .child(s.logon_as.clone()),
            )
            .context_menu(move |menu, window, cx| {
                let v1 = view.clone();
                let v2 = view.clone();
                let v3 = view.clone();
                let v4 = view.clone();
                let u1 = unit.clone();
                let u2 = unit.clone();
                let u3 = unit.clone();
                let u4 = unit.clone();
                menu.accessibility_label("Service actions")
                    .item(
                        PopupMenuItem::new("Start")
                            .icon(I::Play)
                            .disabled(running_cm)
                            .on_click(window.listener_for(
                                &v1,
                                move |this: &mut TaskManagerApp, _, window, cx| {
                                    this.run_service_action(u1.clone(), "start", window, cx);
                                },
                            )),
                    )
                    .item(
                        PopupMenuItem::new("Stop")
                            .icon(I::Square)
                            .disabled(!running_cm)
                            .on_click(window.listener_for(
                                &v2,
                                move |this: &mut TaskManagerApp, _, window, cx| {
                                    this.run_service_action(u2.clone(), "stop", window, cx);
                                },
                            )),
                    )
                    .item(PopupMenuItem::new("Restart").icon(I::RotateCcw).on_click(
                        window.listener_for(
                            &v3,
                            move |this: &mut TaskManagerApp, _, window, cx| {
                                this.run_service_action(u3.clone(), "restart", window, cx);
                            },
                        ),
                    ))
                    .separator()
                    .item(
                        PopupMenuItem::new("Copy service name")
                            .icon(I::Copy)
                            .on_click(window.listener_for(
                                &v4,
                                move |this: &mut TaskManagerApp, _, window, cx| {
                                    this.copy_text(u4.clone(), window, cx);
                                },
                            )),
                    )
            })
            .into_any_element()
    }
}

/// Details page context menu: task control plus priority and affinity.
fn details_context_menu(
    menu: PopupMenu,
    target: ProcTarget,
    view: Entity<TaskManagerApp>,
    window: &mut Window,
    _cx: &mut App,
) -> PopupMenu {
    let pid = target.first_pid;
    let name = target.first_name.clone();
    let name_p1 = name.clone();
    let name_p2 = name.clone();
    let name_p3 = name.clone();
    let v_end = view.clone();
    let v_tree = view.clone();
    let v_eff = view.clone();
    let v_props = view.clone();
    let v_aff = view.clone();
    let v_p1 = view.clone();
    let v_p2 = view.clone();
    let v_p3 = view.clone();
    let v_copy = view.clone();
    let t_end = target.clone();
    let n_eff = name.clone();
    let n_aff = name.clone();
    let cmd = target.cmdline.clone();
    let eff = target.efficiency;

    menu.accessibility_label("Process actions")
        .item(
            PopupMenuItem::new("End task")
                .icon(I::X)
                .danger()
                .on_click(window.listener_for(
                    &v_end,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.end_tasks_now(&t_end.pids, window, cx);
                    },
                )),
        )
        .item(
            PopupMenuItem::new("End task tree")
                .icon(I::GitBranch)
                .danger()
                .on_click(window.listener_for(
                    &v_tree,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.end_task_tree(pid, window, cx);
                    },
                )),
        )
        .item(
            PopupMenuItem::new("Efficiency mode")
                .icon(I::Leaf)
                .checked(eff)
                .on_click(window.listener_for(
                    &v_eff,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        use gpui_kit::component::{WindowExt as _, notification::NotificationType};
                        match actions::set_efficiency(pid, &n_eff, !eff) {
                            Ok(msg) => {
                                window.push_notification((NotificationType::Success, msg), cx)
                            }
                            Err(e) => window.push_notification((NotificationType::Error, e), cx),
                        }
                        this.refresh_lists(cx);
                    },
                )),
        )
        .separator()
        .item(
            PopupMenuItem::new("Set priority: Above normal")
                .icon(I::ArrowUp)
                .on_click(window.listener_for(
                    &v_p1,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.set_priority_for(
                            pid,
                            &name_p1,
                            actions::PriorityClass::AboveNormal,
                            window,
                            cx,
                        );
                    },
                )),
        )
        .item(
            PopupMenuItem::new("Set priority: Normal")
                .icon(I::Minus)
                .on_click(window.listener_for(
                    &v_p2,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.set_priority_for(
                            pid,
                            &name_p2,
                            actions::PriorityClass::Normal,
                            window,
                            cx,
                        );
                    },
                )),
        )
        .item(
            PopupMenuItem::new("Set priority: Below normal")
                .icon(I::ArrowDown)
                .on_click(window.listener_for(
                    &v_p3,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.set_priority_for(
                            pid,
                            &name_p3,
                            actions::PriorityClass::BelowNormal,
                            window,
                            cx,
                        );
                    },
                )),
        )
        .item(
            PopupMenuItem::new("Set affinity…")
                .icon(I::SlidersHorizontal)
                .on_click(window.listener_for(
                    &v_aff,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        let pid = pid;
                        this.open_affinity_dialog(pid, window, cx);
                        let _ = &n_aff;
                    },
                )),
        )
        .separator()
        .item(
            PopupMenuItem::new("Properties")
                .icon(I::Info)
                .on_click(window.listener_for(
                    &v_props,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.open_properties_dialog(pid, window, cx);
                    },
                )),
        )
        .item(
            PopupMenuItem::new("Copy command line")
                .icon(I::Copy)
                .disabled(cmd.is_empty())
                .on_click(window.listener_for(
                    &v_copy,
                    move |this: &mut TaskManagerApp, _, window, cx| {
                        this.copy_text(cmd.clone(), window, cx);
                    },
                )),
        )
}
