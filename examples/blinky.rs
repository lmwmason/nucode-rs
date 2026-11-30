#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut led = board.led;

    loop {
        led.toggle();
        delay_ms(500).await;
    }
}
