# Contributing

## Before a PR

```bash
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo doc --workspace --no-deps --all-features
cargo +1.88 test --workspace --all-features --all-targets
python tools/audit_workspace.py .
cargo deny check
```

The real-window test (`crates/pragma_platform_winit/tests/windows.rs`) is skipped without a
display. On Linux, run it under both window systems:

```bash
Xvfb :99 & DISPLAY=:99 PRAGMA_PLATFORM_BACKEND=x11 PRAGMA_PLATFORM_REQUIRE_DISPLAY=1 \
  cargo test -p pragma_platform_winit --test windows
weston --backend=headless --socket=wayland-test & \
  WAYLAND_DISPLAY=wayland-test PRAGMA_PLATFORM_BACKEND=wayland PRAGMA_PLATFORM_REQUIRE_DISPLAY=1 \
  cargo test -p pragma_platform_winit --test windows
```

It needs the run-time libraries (Ubuntu: `libxkbcommon-x11-0 libx11-xcb1 libxcursor1 libxi6
libxrandr2 libwayland-client0`), plus `xvfb` and `weston` for the servers.

## Module contract

A new crate or module is considered done when it has:

1. **A place in a layer**: an entry in `layers.toml`, dependencies only on lower layers.
2. **A typed error**: `PlatformError` variants (`#[non_exhaustive]`, a stable `code()`), no
   `unwrap`/`expect`/`panic!`/indexing.
3. **Tests**: unit tests for every translation, the behaviour on the scripted backend, the real
   windows in `tests/windows.rs` where the OS is involved.
4. **Documentation**: `//!` in `lib.rs` and an example on every public type; `missing_docs` is
   clean.

## The backend

`winit` is an implementation detail (DECISIONS #3): no `winit` type, trait or error appears in
a public signature. A new value kind gets a pure function in `translate.rs` with a test, and the
same behaviour in `ScriptedPlatform` (DECISIONS #8).

## `unsafe`

Forbidden everywhere (`#![forbid(unsafe_code)]`, DECISIONS #14): the OS FFI stays inside winit.
Allowing it needs a decision record first; then the crate goes into `unsafe_allowed` in
`layers.toml`, every file gets a budget in `[unsafe_budget]`, every block a `// SAFETY:` comment.

## Dependencies

- Pure Rust only (`deny.toml`). Before adding one, run `cargo tree -e build -i cc` and the audit.
- The version goes only into `[workspace.dependencies]`; in the crate, `{ workspace = true }`.
- A new dependency or an exception to the rules means a row in `DECISIONS.md`.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/): `feat(winit): ...`,
`fix(events): ...`, `docs: ...`, `ci: ...`, `refactor(core): ...`. A breaking change is
`feat(core)!: ...` plus an entry in `CHANGELOG.md`.
