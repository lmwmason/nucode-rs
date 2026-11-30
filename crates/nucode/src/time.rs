pub use embassy_time::{Duration, Instant, Ticker};

/// Suspends the calling task for `ms` milliseconds without blocking other tasks.
pub async fn delay_ms(ms: u64) {
    embassy_time::Timer::after_millis(ms).await;
}

/// Suspends the calling task for `us` microseconds without blocking other tasks.
pub async fn delay_us(us: u64) {
    embassy_time::Timer::after_micros(us).await;
}
