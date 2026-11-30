#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_time::with_timeout;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(_board: Board) {
    let mut ticker = Ticker::every(Duration::from_secs(1));
    let started = Instant::now();

    for tick in 0..5u32 {
        ticker.next().await;
        defmt::info!("tick {} at {} ms", tick, started.elapsed().as_millis());
    }

    let result = with_timeout(Duration::from_millis(200), delay_ms(1000)).await;
    defmt::info!("long delay timed out: {}", result.is_err());
}
