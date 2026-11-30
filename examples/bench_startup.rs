//! Measurement firmware: startup latency. Raises a pin as soon as `main` runs. On a scope,
//! trigger on the supply or reset release and measure the time to the pin edge; it includes the
//! HAL init and clock start-up, not only the reset handler.
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::gpio::{Level, Output, OutputDrive};
use nucode::prelude::*;
use panic_probe as _;

#[macro_use]
#[path = "spare.rs"]
mod spare;

#[nucode::main]
async fn main(board: Board) {
    let _pin = Output::new(spare_pin!(board), Level::High, OutputDrive::Standard);
    loop {
        delay_ms(1000).await;
    }
}
