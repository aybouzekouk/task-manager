# Contributing to Task Manager

Thanks for your interest! Bug reports, fixes, new pages and visual polish are
all welcome.

## Development setup

1. Install the build dependencies (Ubuntu 24.04):

   ```bash
   sudo apt update
   sudo apt install -y gcc g++ clang pkg-config libfontconfig-dev libwayland-dev \
     libxkbcommon-x11-dev libx11-xcb-dev libssl-dev libzstd-dev libasound2-dev \
     libvulkan1
   ```

2. Use Rust **1.100 or newer** (`rustup update stable`).

3. Clone, run and test:

   ```bash
   git clone https://github.com/aybouzekouk/task-manager.git
   cd task-manager
   cargo run --release
   cargo test
   cargo fmt
   ```

The first build takes several minutes because GPUI Kit compiles GPUI and its
dependencies. If you cannot install the `-dev` packages system-wide, see
[`.cargo/config.toml.example`](.cargo/config.toml.example) for a local
pkg-config sysroot recipe.

## Project layout

| Path | Responsibility |
|---|---|
| `src/sys/` | Linux backend: `/proc` + `/sys` sampling, desktop entries, systemd services, process actions. Pure Rust, no UI types. |
| `src/app.rs` | `TaskManagerApp` state, polling loop, commands, dialogs, view/list models. |
| `src/view.rs` | Window chrome: GPUI Kit `TitleBar`, navigation rail, status bar, page dispatch. |
| `src/pages_*.rs` | One file per group of pages. |
| `src/ui.rs` | Reusable widgets: app icons, canvas sparklines, stat grid, legends. |
| `src/theme.rs` | Light/dark `Palette` and synchronisation with the GPUI Kit `Theme`. |
| `src/util.rs` | Byte/rate/uptime formatting used across the UI and tests. |

## Conventions

- **Keep data and UI separate.** Anything that reads the system belongs in
  `src/sys/` and returns plain snapshot data. Pages render snapshots; they never
  read `/proc` directly.
- **Colours come from the palette.** Add semantic tokens to `theme.rs` instead of
  hard-coding hex values in pages. Brand tints for third-party app icons live in
  `ui.rs::tint_for`.
- **Prefer GPUI Kit components** (buttons, inputs, dialogs, menus, toasts,
  `v_virtual_list`, `AreaChart`) over new one-off widgets. Add a custom widget only
  when the behaviour or look genuinely needs it.
- **Stay on-demand.** Do not spawn timers or animations in `render`. The UI redraws
  when the sampler produces a new snapshot or a job finishes.
- **Lists stay virtualized.** New tables should use `v_virtual_list` with a stable
  row key and a fixed row height.
- **Async work never blocks the UI thread.** Long-running commands (systemd
  actions, etc.) run on a worker thread and report back through the channel in
  `TaskManagerApp`.
- Run `cargo fmt` before committing; keep new logic covered by tests where it is
  pure or testable without a display.

## Verifying UI changes

GPUI Kit ships an in-process driver that can click, type and inspect the running
app without touching the system pointer. Build a debug binary with the driver
feature and use a socket:

```bash
cargo build --features driver
GPUI_KIT_DRIVER=socket:/tmp/task-manager.sock ./target/debug/task-manager &
printf 'windows\nclick label:"Run new task"\nwait 500\n' | nc -U /tmp/task-manager.sock
```

`find role:button`, `find label:Search processes and services`, `type`, `key`,
`click`, `drag`, `resize` and `wait` are all available. On Linux, screenshots need
an X11 session (`WAYLAND_DISPLAY=` unset) so the window can be captured from X.

## Pull request checklist

- [ ] `cargo fmt --all -- --check` passes
- [ ] `cargo test` passes
- [ ] `cargo build --release` succeeds
- [ ] The change is described in the PR (what, why, how it was tested)
- [ ] Screenshots or a short clip for visual changes (light **and** dark theme)
- [ ] `README.md` / `CHANGELOG.md` updated when behavior or features change

## Reporting bugs

Open an issue using the bug report template and include your Ubuntu version,
desktop session (Wayland or X11), GPU/driver, how you installed the app and the
output of running `task-manager` in a terminal.

## Code of conduct

Be kind and constructive. Harassment or personal attacks are not tolerated.
