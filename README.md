# pragma.component-platform

**pragma.component-platform** is the pure-Rust platform layer of the pragma ecosystem: windows,
the OS event loop, DPI, surfaces through `raw-window-handle`, cursor, clipboard, focus and the
per-user data directory — for Windows and Linux.

It opens windows and turns OS events into plain data. It does no rendering (surfaces are handed
to [pragma_rhi](https://github.com/razedproduction/pragma.component-rhi)), no input mapping
(pragma.component-input reads its events) and has no game loop (the engine's runner drives it).

## Status

**0.0.1: design (M0).** The first milestone is the editor slice of the ecosystem's editor-first
plan (pragma.engine `docs/roadmap.md`, stage E0). See the [roadmap](docs/roadmap.md).

## Place in the stack

```
pragma.engine                 pragma_engine_platform: the runner on the main thread
pragma_platform               <- this repository: windows, event loop, events as data
pragma_rhi                    surfaces from raw-window-handle
OS                            Win32 (Windows), Wayland and X11 (Linux)
```

## A sketch (M1)

```rust
use pragma_platform::{Platform, PlatformConfig, PlatformEvent, WindowConfig};

let mut platform = Platform::new(PlatformConfig::default())?;      // main thread only
let window = platform.create_window(WindowConfig::new("pragma"))?;
let surface = device.create_surface(platform.window_handles(window)?)?;   // pragma_rhi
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

## Design

- [Roadmap](docs/roadmap.md)
- [Decision log](DECISIONS.md)

## Reliability

The ecosystem's rules: pure Rust (no C/C++ compiled into the tree), no panics in the library,
typed `#[non_exhaustive]` errors, CI on Windows and Linux.

## Platforms

Windows and Linux (x86_64): Win32 on Windows; Wayland and X11 on Linux.

## License

[MIT](LICENSE) © 2026 razed
