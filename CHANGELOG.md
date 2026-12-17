# Changelog

The format is [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), versioning is [SemVer](https://semver.org/).

## [Unreleased]

### Fixed

- Update the locked Wayland dependency `owned_ttf_parser` from the yanked 0.25.1 to 0.25.3
  and pair it with `ab_glyph` 0.2.33 to restore Linux builds.

### Added

- Window-scoped file hover and drop events with native paths and one cancellation per drag
  leaving a window. Scripted tests can use `hover_file`, `drop_file` and `cancel_file_hover`.

## [0.1.0] - 2026-12-10

The editor slice (M1, DECISIONS #10–#16).

### Added

- `pragma_platform_core`: the `PlatformBackend` trait; `PlatformEvent` (close, resize, scale
  factor, focus, minimize, restore, occlusion, keys with physical and logical keys, repeat and
  modifiers, text input, mouse buttons, cursor moved / entered / left, wheel in lines and pixels,
  raw mouse motion, wake-ups) and `PlatformEvents` with timestamps; `WindowId`, physical and
  logical sizes; `PlatformConfig`, `WindowConfig`, `WindowInfo`, `CursorGrab`; `PlatformError`
  with stable codes; `WindowHandles` (`raw-window-handle` 0.6) for pragma_rhi surfaces; `Waker`;
  `data_dir`, `create_data_dir`, `validate_app_id`; `run_frames`, the per-frame callback loop.
- `pragma_platform_winit`: `WinitPlatform` over winit 0.30.13 — windows (create, close, resize,
  minimize and restore, title, visibility, focus), DPI, cursor visibility and grab (`Locked`
  falls back to `Confined`), the non-blocking `pump(timeout)`, wake-ups from other threads, the
  main-thread check, backend panics caught and reported. Libwayland and the X11 libraries are
  loaded at run time.
- `pragma_platform_test`: `ScriptedPlatform`, the headless backend with the same API, scripted
  user and OS actions and a simulated clock.
- `pragma_platform`: the facade (`Platform`, `ScriptedPlatform` behind the `scripted` feature,
  a `prelude`) and the `window` example.
- Tests: translation of every winit value kind, the scripted backend, a miniature runner through
  the editor slice, real-window lifecycle tests for Xvfb, headless weston and Windows.
- `docs/architecture.md`.

## [0.0.1] - 2026-12-10

The foundation (M0).

### Added

- README, DECISIONS #1–#9, the roadmap.
- The workspace: edition 2024, the pinned toolchain 1.99.0, MSRV 1.88, strict lints (no panics,
  `unwrap`, `expect` or indexing; `unsafe` forbidden); `deny.toml`, `layers.toml` and
  `tools/audit_workspace.py` from the sibling repositories.
- CI on Windows and Linux: fmt, clippy, test, doc, MSRV, cargo-deny, the purity and layers audit;
  Dependabot for GitHub Actions; issue and PR templates; CONTRIBUTING.

[Unreleased]: https://github.com/razedproduction/pragma.component-platform/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/razedproduction/pragma.component-platform/compare/v0.0.1...v0.1.0
[0.0.1]: https://github.com/razedproduction/pragma.component-platform/releases/tag/v0.0.1
