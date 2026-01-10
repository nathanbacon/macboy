//! Platform-specific time handling for WASM and native targets.
//! 
//! This module provides a unified `Time` type that works across both
//! WebAssembly and native platforms, abstracting away the differences
//! in how time is measured on each platform.

// For WASM, we use a simple counter instead of SystemTime
#[cfg(target_arch = "wasm32")]
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(not(target_arch = "wasm32"))]
use std::time::SystemTime;

#[cfg(target_arch = "wasm32")]
static WASM_TIME_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Platform-specific time type for WASM
#[cfg(target_arch = "wasm32")]
#[derive(Debug, Clone, Copy)]
pub struct Time(u64);

#[cfg(target_arch = "wasm32")]
impl Time {
    pub fn now() -> Self {
        Time(WASM_TIME_COUNTER.fetch_add(1, Ordering::SeqCst))
    }
    
    pub fn duration_since(&self, earlier: Time) -> Result<std::time::Duration, ()> {
        if self.0 >= earlier.0 {
            Ok(std::time::Duration::from_secs(self.0 - earlier.0))
        } else {
            Err(())
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl std::ops::Sub<std::time::Duration> for Time {
    type Output = Time;
    
    fn sub(self, duration: std::time::Duration) -> Time {
        Time(self.0.saturating_sub(duration.as_secs()))
    }
}

/// Platform-specific time type for native targets
#[cfg(not(target_arch = "wasm32"))]
pub type Time = SystemTime;

/// Get the current time for the target platform
#[cfg(target_arch = "wasm32")]
pub fn now() -> Time {
    Time::now()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> Time {
    SystemTime::now()
}
