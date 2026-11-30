//! Measurement firmware: toggles a pin every millisecond from a `Ticker`.
//! A frequency counter or scope on the pin should read 500 Hz; deviation and jitter are the
//! timer accuracy of the executor's time driver.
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
    let mut pin = Output::new(spare_pin!(board), Level::Low, OutputDrive::Standard);
    let mut ticker = Ticker::every(Duration::from_millis(1));
    loop {
        pin.toggle();
        ticker.next().await;
    }
}
