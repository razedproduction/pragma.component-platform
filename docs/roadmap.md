# pragma.component-platform roadmap

The principle, as in the other components: **a vertical slice before breadth**. M1 is exactly
what the ecosystem's editor-first plan needs (pragma.engine `docs/roadmap.md`, stage E0): a window
with a surface, the runner-friendly loop and events as data. Everything else comes after.

Legend: ✅ done · 🚧 in progress · 📋 planned

| Milestone | Version | Essence | Status |
|---|---|---|---|
| M0 | 0.0.1 | Repository foundation and design | ✅ |
| M1 | 0.1.0 | **Editor slice**: windows, `pump`, events as data, DPI, handles, focus and minimize, data directory, the scripted backend | ✅ |
| M2 | 0.2.0 | Tools: cursor icons and grab, clipboard, IME, file drops, several windows, monitors, fullscreen, single instance | 🚧 |
| M3 | 0.3.0 | Hardening: display changes and surface loss, record and replay of event streams, soak, fuzzing, semver | 📋 |
| M4 | 1.0.0 | Stable API, publication | 📋 |

Requirements from other repositories: runtime PL1 (issue #1) is covered by M1 (pump, focus,
minimize, data directory, errors) and M2 (single instance).

---

## M0 — Foundation and design

- [x] README, DECISIONS #1–#9, roadmap
- [x] Workspace and CI with the siblings' rules; crates `pragma_platform_core` (events, ids,
      errors, configs; layer 0), `pragma_platform_winit` (the backend; layer 1),
      `pragma_platform_test` (the scripted backend; layer 1), the facade `pragma_platform` (2)
- [x] **Owner decision:** the `winit` backend confirmed (DECISIONS #3)
- [x] [Architecture document](architecture.md): the API, the event model, threading (main
      thread only), the backend boundary

## M1 — Editor slice (0.1.0)

Stage E0 of the editor-first plan; the engine's `clear` example and `sandbox` run on it.

- [x] `Platform::new` on the main thread (a typed error elsewhere); `PlatformConfig`
- [x] Windows: create with title, size, resizable, decorations, visibility; close; resize;
      minimize and restore; the window's scale factor and physical / logical sizes
- [x] `pump(timeout)` returning `PlatformEvents` (DECISIONS #4); `wake()` from other threads
- [x] `PlatformEvent`: close requested, resized, scale factor changed, focused, minimized,
      restored, occluded; keyboard (physical key, logical key, repeat, modifiers), text input,
      mouse buttons, cursor moved, raw mouse motion, wheel (lines and pixels), cursor entered and
      left — raw, without mapping (input maps them)
- [x] `window_handles(window)`: `raw-window-handle` window and display handles for pragma_rhi
- [x] Cursor visibility and grab (the editor's fly camera)
- [x] `data_dir(app_id)` (DECISIONS #7)
- [x] `PlatformError` with stable codes; backend panics caught at the boundary
- [x] `ScriptedPlatform` (DECISIONS #8) with the same API
- [x] Tests: event translation per backend event kind; window lifecycle on Xvfb, a headless
      Wayland compositor and Windows CI; no panic on closed or unknown windows

Implementation notes: DECISIONS #10–#16 (the winit features, the purity exceptions, the API
shape, the event model, threads and panics, the window tests, the data directory). On Wayland
minimize is not reported (the protocol has no minimized state, DECISIONS #13).

**Done when:** pragma.engine's `clear` example opens a window, clears it through pragma_rhi,
handles resize, minimize and DPI changes on Windows, X11 and Wayland, and quits cleanly. The
platform side of this is covered by the window tests and the `window` example; the check itself
runs in pragma.engine (stage E0).

## M2 — Tools (0.2.0)

What the editor needs after its shell (stages E3–E4).

- [ ] Cursor icons (arrows, text, resize, hand, move) and confinement
- [ ] Clipboard text, get and set (the UI's text fields)
- [ ] IME: enable per window, preedit and commit events, the candidate window position
- [x] Translate and script file hover/drop with paths and window-wide cancellation
- [ ] Verify native file drags on Windows and Linux, including backend limitations
- [ ] Several windows (detached editor panels); monitors with positions, sizes, scale factors and
      video modes; borderless fullscreen and exclusive fullscreen
- [ ] Single-instance check on the data directory (runtime PL1, nice to have)

### E4 step 1 review — 2026-12-16

[Implementation diff](https://github.com/razedproduction/pragma.component-platform/compare/6a4c6b821f2c21c9781f27d5e409bd55d6dd1d98...02cbb1f684bcce093c3bb70051a4b9bb32115415)
(`6a4c6b8..02cbb1f`, branch `codex/e4-file-drop`, link available after publication).

- Additive API in the non-exhaustive event enum. `FileHovered` and `FileDropped` own a
  `PathBuf`. winit 0.30.13 emits one pathless cancellation for a multi-file drag, so
  `FileHoverCancelled` carries only the window. ScriptedPlatform mirrors all three events.
- Windows passed fmt, strict Clippy and rustdoc, all-feature tests with a required display,
  MSRV 1.88 all targets and doctests, facade checks without defaults and with scripted only,
  and the 30-frame window example. Workspace audit passed with accepted warnings and zero
  unsafe occurrences. Linux dependency tree confirmed the Wayland log feature is off.
- Cargo deny failed on inherited RUSTSEC-2026-0192 and yanked owned_ttf_parser 0.25.1
  through winit. Manifests and lockfile unchanged.
- Translation tests inject winit events. No desktop file drag, Linux execution or hosted CI.
  Review question: how should the editor expose import when a compositor backend delivers
  no file events? The pinned Wayland implementation has no matching event producer.

### E4 step 1 dependency follow-up — 2026-12-17

- [Range from bde02f6](https://github.com/razedproduction/pragma.component-platform/compare/bde02f6...codex/e4-file-drop).
  Only the locked version and checksum of owned_ttf_parser changed. No API or feature changes.
- Windows passed fmt, strict Clippy, workspace tests, docs, both reduced feature checks,
  Rust 1.88 all targets and doctests, the 30-frame window demo and audit (warnings).
  The Linux dependency tree keeps wayland-backend/log off. Native Linux testing awaits CI.
- Local cargo deny cleared the yanked version but still flags RUSTSEC-2026-0192
  on ttf-parser 0.25.1. No suppression. Which upstream release will replace it
  while retaining Wayland title text?

### E4 Linux build review — 2026-12-17

- [Changes since 944577d](https://github.com/razedproduction/pragma.component-platform/compare/944577d...codex/e4-file-drop):
  lock ab_glyph 0.2.33, no API or feature changes. In [CI on 944577d](https://github.com/razedproduction/pragma.component-platform/actions/runs/49936487939)
  Ubuntu and MSRV failed because 0.2.32 accessed a now-private field in
  owned_ttf_parser 0.25.3. Windows, cargo-deny and the workspace audit passed.
- Windows passed fmt, strict Clippy and rustdoc, workspace tests with display required,
  core-only and scripted checks, 1.88 all targets and doctests, the 30-frame demo and
  workspace audit (warnings). Linux GNU cross-checks passed on pinned Rust and 1.88
  with all targets/features, plus strict Clippy on pinned Rust. Wayland log remains off.
  Hosted rerun, native Linux execution and desktop drag tests remain pending.
- Local cargo deny still fails only on [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192.html).
  The updated ab_glyph still needs owned_ttf_parser and thus ttf-parser. No suppression.
  winit 0.30.13 requires sctk-adwaita 0.10.x. Its no-title option loses text and
  crossfont requires native font libraries. Can upstream expose the pure Rust skrifa
  renderer available in sctk-adwaita 0.12 while preserving decision #10 and MSRV?

## M3 — Hardening (0.3.0)

- [ ] Display changes, GPU switches and surface loss as events; recovery documented with the
      renderer
- [ ] Recording and replay of event streams (the engine's `FrameInput` recording builds on it)
- [ ] Soak test: windows created and destroyed for hours, memory does not grow
- [ ] Fuzzing of the event translation with arbitrary backend sequences (scripted backend)
- [ ] `cargo semver-checks`; benchmarks of `pump` (allocation-free when idle)

## M4 — 1.0.0

- [ ] API review; `#[non_exhaustive]` everywhere it belongs; every public item documented with
      an example; publication

## Out of scope

Rendering and surfaces' GPU side (pragma_rhi), input mapping, gamepads and action maps
(pragma.component-input), the game loop (the engine's runner), audio devices
(pragma.component-audio), file formats, macOS, mobile and web (DECISIONS #1, #2). A native crash
handler hook is a growth path after 1.0.
