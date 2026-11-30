//! Measurement firmware: interrupt-to-response latency.
//! Wire spare pin 1 (output) to spare pin 2 (input). Spare pin 3 goes high when the input edge
//! has been handled. On a two-channel scope, the delay between pin 1 rising and pin 3 rising is
//! the latency of the async GPIO wake path (edge, interrupt, executor wake, task resume).
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::gpio::{Input, Level, Output, OutputDrive, Pull};
use nucode::prelude::*;
use panic_probe as _;

#[macro_use]
#[path = "spare.rs"]
mod spare;

#[nucode::main]
async fn main(board: Board) {
    let mut stimulus = Output::new(spare_pin!(board), Level::Low, OutputDrive::Standard);
    let mut input = Input::new(spare_pin2!(board), Pull::None);
    let mut response = Output::new(spare_pin3!(board), Level::Low, OutputDrive::Standard);

    loop {
        let wait = input.wait_for_rising_edge();
        let fire = async {
            delay_ms(5).await;
            stimulus.set_high();
        };
        embassy_futures::join::join(wait, fire).await;
        response.set_high();
        delay_ms(5).await;
        stimulus.set_low();
        response.set_low();
        delay_ms(20).await;
    }
}
