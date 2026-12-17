# pragma.component-platform

**pragma.component-platform** is the pure-Rust platform layer of the pragma ecosystem: windows,
the OS event loop, DPI, surfaces through `raw-window-handle`, cursor, clipboard, focus and the
per-user data directory — for Windows and Linux.

It opens windows and turns OS events into plain data. It does no rendering (surfaces are handed
to [pragma_rhi](https://github.com/razedproduction/pragma.component-rhi)), no input mapping
(pragma.component-input reads its events) and has no game loop (the engine's runner drives it).

## Status

**0.1.0: the editor slice (M1).** Windows, the runner-friendly `pump`, events as data, DPI,
`raw-window-handle` handles, focus and minimize, cursor grab, the per-user data directory and the
headless `ScriptedPlatform` — what stage E0 of the ecosystem's editor-first plan
(pragma.engine `docs/roadmap.md`) needs. The unreleased M2 slice adds file drag events to both
backends. Clipboard, IME, monitors and fullscreen
come with M2. See the [roadmap](docs/roadmap.md).

## Place in the stack

```
pragma.engine                 pragma_engine_platform: the runner on the main thread
pragma_platform               <- this repository: windows, event loop, events as data
pragma_rhi                    surfaces from raw-window-handle
OS                            Win32 (Windows), Wayland and X11 (Linux)
```

## Usage

```toml
[dependencies]
pragma_platform = { git = "https://github.com/razedproduction/pragma.component-platform" }
```

```rust
use pragma_platform::prelude::*;
use pragma_platform::{Platform, PlatformConfig};

let mut platform = Platform::new(&PlatformConfig::default())?;     // main thread only
let window = platform.create_window(&WindowConfig::new("pragma"))?;
let surface = instance.create_surface(platform.window_handles(window)?)?;  // pragma_rhi
loop {
    let events = platform.pump(timeout)?;                           // non-blocking, data only
    for event in events.iter() {
        match event {
            PlatformEvent::CloseRequested { .. } => return Ok(()),
            PlatformEvent::Resized { size, .. } => surface.resize(*size)?,
            _ => {}
        }
    }
    // the engine's frame
}
```

Tests and CI use the headless `ScriptedPlatform` (feature `scripted`) with the same
`PlatformBackend` API: windows without an OS, events injected by the test. A runnable example:
`cargo run -p pragma_platform --example window`.

## Crates

| Crate | Layer | Purpose |
|---|---|---|
| `pragma_platform_core` | 0 | events, ids, configs, errors, handles, `data_dir`, the `PlatformBackend` trait |
| `pragma_platform_winit` | 1 | the OS backend over `winit` (Win32, Wayland, X11) |
| `pragma_platform_test` | 1 | `ScriptedPlatform`, the headless backend |
| `pragma_platform` | 2 | the facade |

## Design

- [Architecture](docs/architecture.md)
- [Roadmap](docs/roadmap.md)
- [Decision log](DECISIONS.md)
- [Contributing](CONTRIBUTING.md), [Changelog](CHANGELOG.md)

## Reliability

The ecosystem's rules: pure Rust (no C/C++ compiled into the tree; the system window libraries
are loaded at run time, DECISIONS #10, #11), no `unsafe` in any crate, no panics in the library
(backend panics are caught and reported), typed `#[non_exhaustive]` errors with stable codes, CI
on Windows and Linux (window tests under Xvfb and a headless Wayland compositor). Toolchain
1.99.0, MSRV 1.88.

On Linux the run time needs libwayland-client or libX11/libxcb, libxkbcommon(-x11), libXcursor,
libXi and libXrandr — the libraries every desktop has.

## Platforms

Windows and Linux (x86_64): Win32 on Windows; Wayland and X11 on Linux.

## License

[MIT](LICENSE) © 2026 razed
