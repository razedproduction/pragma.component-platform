# pragma.component-platform architecture

The platform layer opens windows and turns OS events into data. This document describes the
crates, the API, the event model, the threading rules and the backend boundary as of M1
(0.1.0). Decisions are referenced as `#N` ([DECISIONS.md](../DECISIONS.md)).

## Crates

| Crate | Layer | Contents |
|---|---|---|
| `pragma_platform_core` | 0 | `PlatformBackend`, `PlatformEvent` and the keyboard and mouse data, ids, sizes, configs, `PlatformError`, `WindowHandles`, `Waker`, `data_dir` |
| `pragma_platform_winit` | 1 | `WinitPlatform`: the OS backend over winit (#3, #10) |
| `pragma_platform_test` | 1 | `ScriptedPlatform`: the headless backend (#8) |
| `pragma_platform` | 2 | the facade: everything of core, `Platform` (feature `winit`, default), `ScriptedPlatform` (feature `scripted`), a `prelude` |

A crate depends only on lower layers (`layers.toml`, checked by `tools/audit_workspace.py`).
Consumers depend on the facade; a headless consumer (the input component's tests) can turn
`default-features` off and enable `scripted` only, without winit in its tree.

## The API

```text
PlatformBackend
├── create_window(&WindowConfig) -> WindowId          logical size, title, resizable, decorations, visible
├── close_window(WindowId)                            the id is unknown from then on
├── windows() / window_info(WindowId) -> WindowInfo   physical size, scale factor, focus, minimized, …
├── set_title / request_inner_size / set_minimized / set_visible / focus_window
├── set_cursor_visible / set_cursor_grab(CursorGrab) -> CursorGrab   Locked falls back to Confined
├── window_handles(WindowId) -> WindowHandles         raw-window-handle 0.6, for pragma_rhi
├── pump(Duration) -> PlatformEvents                  one OS loop iteration, events as data
└── waker() -> Waker                                  wakes pump from any thread
```

Every fallible call returns `PlatformResult<T>`; `PlatformError` is `#[non_exhaustive]` and
each variant has a stable `code()` (`platform.unknown_window`, …). A call on a closed or unknown
window is `UnknownWindow`, never a panic (#6, #12).

`WinitPlatform::new(&PlatformConfig)` creates the OS platform; `ScriptedPlatform::new()` the
headless one. `run_frames(platform, timeout, frame)` is the callback form of the loop.

## The loop

The host owns the loop (#4). Once per frame it calls `pump(timeout)`:

```text
host frame ──► pump(timeout) ──► winit pump_app_events(timeout, &mut App)
                                   │  callbacks: window_event / device_event / user_event
                                   │  App translates each into PlatformEvent, stamps it,
                                   │  queues it
                                   ◄─ returns after one iteration
              ◄── PlatformEvents (the queue, moved out)
```

`pump` waits at most `timeout` for the first event (`Duration::ZERO` polls) and returns early
when a `Waker` sends its wake-up through winit's proxy. Nothing else runs on its own: no thread
is spawned, no callback reaches the host.

`create_window` runs one zero-timeout iteration, because winit 0.30 creates windows only inside
its callbacks: the request is parked in the `App`, served in the first callback of the
iteration, and the result returned (#12). Events other callbacks produce in that iteration stay
queued for the next `pump`.

## The event model

`PlatformEvent` is plain data (#5): window ids, sizes, keys, no references into the backend.
`PlatformEvents` keeps them in delivery order, each with a `Timestamp` (time since the platform
was created, #13).

| Source | Event |
|---|---|
| file drag | One `FileHovered` or `FileDropped` per native path. A single `FileHoverCancelled` clears the whole hover for that window (winit 0.30.13). Delivery depends on OS support. Accept drops without prior hover and clear previews on drop too. |
| close button | `CloseRequested` (the window stays open until the host closes it) |
| size change | `Resized` with the physical size; the initial size right after creation |
| 0 × 0 size, OS minimized state | `Minimized` / `Restored` (no zero-size `Resized`) |
| DPI change | `ScaleFactorChanged`, then `Resized` when the physical size changes |
| focus, occlusion | `Focused`, `Occluded` |
| keyboard | `Key` (physical key, logical key, state, repeat), `ModifiersChanged`, `TextInput` |
| mouse | `MouseButton`, `CursorMoved`, `CursorEntered`, `CursorLeft`, `MouseWheel` (lines or pixels) |
| device | `RawMouseMotion` (while a window of the platform has the focus) |
| `Waker` | `WakeRequested` |

Events of a window closed in the meantime are dropped, including those already queued. Input
is raw: mapping to actions is pragma.component-input's job.

## Threads

The OS loops of Win32, X11 and Wayland belong to the main thread, and winit creates its loop
once per process (#14):

- `WinitPlatform::new` on another thread is `NotMainThread` (unless
  `PlatformConfig::any_thread`, which tests use); a second platform is `AlreadyCreated`.
- `WinitPlatform` is neither `Send` nor `Sync`; all calls happen on its thread.
- `Waker` is `Send + Sync + Clone`; after the platform is dropped, `wake` is `EventLoopClosed`.
- `WindowHandles` is `Send + Sync`; it keeps the OS window alive while a surface uses it.

`ScriptedPlatform` has none of these limits: any number per process, on any thread.

## The backend boundary

No winit type, trait or error appears in a public signature (#3). Inside
`pragma_platform_winit`:

- `translate.rs` holds one pure function per winit value kind (keys, buttons, wheel deltas,
  modifiers, sizes, grabs, minimize tracking) and is unit-tested without a display;
- `lib.rs` holds the `App` (the callback side: windows by id, the queue, the pending creation)
  and `WinitPlatform` (the host side: the panic boundary, the `PlatformBackend` impl);
- `thread.rs` holds the main-thread check.

Every call into winit runs inside `catch_unwind`; a panic becomes `BackendPanicked` and poisons
the platform. Replacing winit with own backends later changes only this crate.

## Testing

- Core and translation: unit tests and doctests, no display.
- `ScriptedPlatform`: the same API with scripted user and OS actions; the facade's `runner`
  test drives a miniature engine runner through the editor slice.
- Real windows: `crates/pragma_platform_winit/tests/windows.rs`, a `harness = false` binary on
  the main thread, run in CI under Xvfb, headless weston and on Windows (#15).
