# pragma.component-platform roadmap

The principle, as in the other components: **a vertical slice before breadth**. M1 is exactly
what the ecosystem's editor-first plan needs (pragma.engine `docs/roadmap.md`, stage E0): a window
with a surface, the runner-friendly loop and events as data. Everything else comes after.

Legend: ✅ done · 🚧 in progress · 📋 planned

| Milestone | Version | Essence | Status |
|---|---|---|---|
| M0 | 0.0.1 | Repository foundation and design | ✅ |
| M1 | 0.1.0 | **Editor slice**: windows, `pump`, events as data, DPI, handles, focus and minimize, data directory, the scripted backend | ✅ |
| M2 | 0.2.0 | Tools: cursor icons and grab, clipboard, IME, file drops, several windows, monitors, fullscreen, single instance | 📋 |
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
- [ ] File drops (hover, drop, cancel) with paths
- [ ] Several windows (detached editor panels); monitors with positions, sizes, scale factors and
      video modes; borderless fullscreen and exclusive fullscreen
- [ ] Single-instance check on the data directory (runtime PL1, nice to have)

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
