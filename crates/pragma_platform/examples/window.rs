//! Opens a window and prints its events until it is closed: the editor slice's smoke test.
//!
//! ```text
//! cargo run -p pragma_platform --example window
//! ```
//!
//! `--frames N` quits after N frames (CI runs it under Xvfb and Wayland that way).

use std::process::ExitCode;
use std::time::Duration;

use pragma_platform::prelude::*;
use pragma_platform::{Platform, PlatformConfig, data_dir, raw_window_handle::HasWindowHandle};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error [{}]: {err}", err.code());
            ExitCode::FAILURE
        }
    }
}

fn run() -> PlatformResult<()> {
    let mut args = std::env::args().skip(1);
    let mut max_frames = None;
    while let Some(arg) = args.next() {
        if arg == "--frames" {
            max_frames = args.next().and_then(|n| n.parse::<u64>().ok());
        }
    }

    let mut platform =
        Platform::new(&PlatformConfig::default().with_app_id("pragma-platform-example"))?;
    let window = platform.create_window(&WindowConfig::new("pragma_platform: window"))?;
    let info = platform.window_info(window)?;
    let handles = platform.window_handles(window)?;
    println!(
        "window {window}: {:?} physical at scale {}, handle {:?}",
        info.inner_size,
        info.scale_factor,
        handles.window_handle().map(|handle| handle.as_raw())
    );
    println!("data directory: {:?}", data_dir("pragma-platform-example"));

    let mut frame = 0_u64;
    loop {
        for event in platform.pump(Duration::from_millis(16))?.iter() {
            println!("{event:?}");
            if let PlatformEvent::CloseRequested { window } = event {
                platform.close_window(*window)?;
                return Ok(());
            }
        }
        frame = frame.saturating_add(1);
        if max_frames.is_some_and(|max| frame >= max) {
            platform.close_window(window)?;
            return Ok(());
        }
    }
}
