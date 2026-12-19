# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/)
and this project follows [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- **Customizable table columns** on the Processes and Details pages: drag header
  dividers to resize columns, drag headers to reorder them (Memory before CPU,
  etc.), double-click a divider to reset its width, and right-click a header for
  a column checklist (hide CPU, etc.) plus reset actions. Column order, widths
  and visibility persist in `~/.config/task-manager/settings.json`, invalid or
  outdated settings are normalized on load (at least one column always stays
  visible), and wide tables scroll horizontally with the header pinned to the
  rows beneath it. Added unit tests for layout normalization, clamping,
  reordering, visibility, reset and settings round-trips.
- **GPU engine column** (optional, hidden by default): shows the busiest GPU
  engine per process and app group — such as `3D`, `Copy`, `Video Decode`,
  `Video Encode`, `Compute`, `JPEG` or `Optical Flow` — derived from DRM
  `fdinfo` engine counters on Intel/AMD and `nvidia-smi pmon` on NVIDIA, and is
  sortable like any other column.
- **NVIDIA GPU support**: GPUs on the NVIDIA proprietary driver are queried
  through `nvidia-smi`, since the driver exposes no DRM `fdinfo` counters. The
  GPU page now shows live utilization, dedicated VRAM, Graphics/Memory/Encoder/
  Decoder engine bars, temperature, power draw, core/memory clocks and real
  memory-usage history; per-process GPU usage and memory are filled in on the
  Processes page via `nvidia-smi pmon` and compute-app accounting.
- Parser unit tests for the `nvidia-smi` GPU and process queries, plus dark/light
  NVIDIA screenshots.

### Fixed

- The GPU page no longer shows zeroed/empty values on NVIDIA systems, and the GPU
  memory graph now records actual usage history instead of deriving it from the
  utilization curve.

## [0.1.0] - 2026-12-15

First public release.

### Added

- **Processes page** with five live summary tiles (CPU, Memory, Disk, Network,
  GPU), heat-mapped table, Apps grouping from systemd user scopes and XDG desktop
  entries, Background and System sections, sorting, full-text search and a rich
  context menu (End task, Efficiency mode, Suspend/Resume, Go to details,
  Properties, Open file location, Search online, Copy command line/PID).
- **Performance page** with resource tiles and GPUI Kit `AreaChart` detail graphs
  for CPU (including a live graph per logical processor), Memory (with a
  composition bar), Disk, Network and GPU (with per-engine utilization).
- **Details page** with a dense sortable process table, End task tree, priority
  changes and a processor affinity dialog.
- **Services page** backed by systemd (`systemctl show`), Start/Stop/Restart via
  `pkexec`.
- **Startup apps page** with XDG autostart inventory and real enable/disable
  toggling that can be reversed.
- **Users page** with expandable per-user process lists.
- **App history page** with cumulative CPU time per app.
- **Settings page**: Light/Dark/System theme, real-time update speed
  (0.5 s / 1 s / 4 s / Paused), startup page, confirmation and compact-rail
  preferences, persisted to `~/.config/task-manager/settings.json`.
- Custom Windows 11–inspired title bar (GPUI Kit `TitleBar`), expandable
  navigation rail, status bar, toast notifications and keyboard shortcuts.
- Light and dark themes with a shared palette synchronised into the GPUI Kit theme.
- Background sampler thread with double-buffered snapshots, on-demand redraws,
  cached process metadata and 120-sample history ring buffers.
- Install script (`scripts/install.sh`), desktop entry, app icon, CI and release
  GitHub Actions workflows, and a test suite (9 tests).

[Unreleased]: https://github.com/aybouzekouk/task-manager/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/aybouzekouk/task-manager/releases/tag/v0.1.0
