//! Task Manager for Linux — a Windows 11 Task Manager–style system monitor
//! built on GPUI Kit (gpui-kit.com).

mod app;
mod columns;
mod pages_perf;
mod pages_processes;
mod pages_settings;
mod pages_tables;
mod settings;
mod sys;
#[cfg(test)]
mod tests;
mod theme;
mod ui;
mod util;
mod view;

use gpui_kit::*;

use app::{EndTask, FocusSearch, NextPage, PrevPage, RefreshNow, TaskManagerApp, ToggleNav};
use settings::Settings;

fn main() {
    let settings = Settings::load();
    let width = settings.window_width.clamp(1000.0, 4000.0);
    let height = settings.window_height.clamp(640.0, 3000.0);

    application()
        .with_assets(gpui_kit::assets::AllAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-f", FocusSearch, Some("TaskManager")),
                KeyBinding::new("f5", RefreshNow, Some("TaskManager")),
                KeyBinding::new("ctrl-r", RefreshNow, Some("TaskManager")),
                KeyBinding::new("delete", EndTask, Some("TaskManager")),
                KeyBinding::new("ctrl-tab", NextPage, Some("TaskManager")),
                KeyBinding::new("ctrl-shift-tab", PrevPage, Some("TaskManager")),
                KeyBinding::new("ctrl-b", ToggleNav, Some("TaskManager")),
            ]);

            let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(1000.), px(640.))),
                // Draw our own Windows 11 style title bar and window controls
                // (GPUI Kit's TitleBar) instead of the compositor's frame.
                window_decorations: Some(WindowDecorations::Client),
                app_id: Some("task-manager".into()),
                titlebar: Some(TitlebarOptions {
                    title: Some("Task Manager".into()),
                    appears_transparent: true,
                    traffic_light_position: None,
                }),
                ..Default::default()
            };

            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| TaskManagerApp::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
