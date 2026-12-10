# pragma_platform

The pure-Rust platform layer of the pragma engine: windows, the OS event loop as data, DPI and
`raw-window-handle` handles for surfaces, cursor grab, focus and minimize, the per-user data
directory — on Windows and Linux (Wayland and X11). See the
[repository](https://github.com/razedproduction/pragma.component-platform) for the design.

- `Platform` (feature `winit`, default): the OS backend.
- `ScriptedPlatform` (feature `scripted`): the headless backend for tests.

License: MIT.
