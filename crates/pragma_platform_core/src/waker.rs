//! [`Waker`]: wakes a waiting [`pump`](crate::PlatformBackend::pump) from any thread.

use std::fmt;
use std::sync::Arc;

use crate::PlatformResult;

/// Wakes the platform's [`pump`](crate::PlatformBackend::pump) from another thread (an asset
/// loader finished, a job wants a frame): the pump returns early with a
/// [`WakeRequested`](crate::PlatformEvent::WakeRequested) event. Cheap to clone.
///
/// ```
/// use std::sync::Arc;
/// use std::sync::atomic::{AtomicUsize, Ordering};
/// use pragma_platform_core::Waker;
///
/// let wakes = Arc::new(AtomicUsize::new(0));
/// let counter = Arc::clone(&wakes);
/// let waker = Waker::new(move || {
///     counter.fetch_add(1, Ordering::Relaxed);
///     Ok(())
/// });
/// let other_thread = waker.clone();
/// std::thread::spawn(move || other_thread.wake()).join().unwrap()?;
/// assert_eq!(wakes.load(Ordering::Relaxed), 1);
/// # Ok::<(), pragma_platform_core::PlatformError>(())
/// ```
#[derive(Clone)]
pub struct Waker {
    wake: Arc<dyn Fn() -> PlatformResult<()> + Send + Sync>,
}

impl Waker {
    /// A waker that calls `wake` (a backend's way to interrupt its wait).
    pub fn new(wake: impl Fn() -> PlatformResult<()> + Send + Sync + 'static) -> Self {
        Self {
            wake: Arc::new(wake),
        }
    }

    /// Wakes the pump.
    ///
    /// # Errors
    ///
    /// [`PlatformError::EventLoopClosed`](crate::PlatformError::EventLoopClosed) when the
    /// platform was dropped.
    pub fn wake(&self) -> PlatformResult<()> {
        (self.wake)()
    }
}

impl fmt::Debug for Waker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Waker").finish_non_exhaustive()
    }
}
