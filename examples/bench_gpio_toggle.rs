//! Measurement firmware: toggles a pin in a tight loop. Probe the pin with a scope or logic
//! analyzer; the period gives the GPIO write latency of the HAL path. Produces no numbers by itself.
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
    loop {
        pin.set_high();
        pin.set_low();
    }
}
