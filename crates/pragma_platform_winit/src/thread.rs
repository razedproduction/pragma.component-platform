//! Whether the current thread is the process's main thread, without `unsafe`.

/// `Some(true)` on the main thread, `Some(false)` elsewhere, `None` when the OS gives no answer
/// without FFI (then winit's own check runs, and its panic is caught and mapped to
/// [`NotMainThread`](pragma_platform_core::PlatformError::NotMainThread)).
pub(crate) fn is_main_thread() -> Option<bool> {
    #[cfg(target_os = "linux")]
    {
        // `/proc/thread-self` links to `<pid>/task/<tid>`; the main thread's tid is the pid.
        let link = std::fs::read_link("/proc/thread-self").ok()?;
        let link = link.to_str()?;
        let mut parts = link.split('/');
        let pid = parts.next()?;
        let _task = parts.next()?;
        let tid = parts.next()?;
        Some(pid == tid)
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    #[cfg(target_os = "linux")]
    fn spawned_threads_are_not_main() {
        assert_eq!(
            std::thread::spawn(super::is_main_thread).join().unwrap(),
            Some(false)
        );
    }
}
