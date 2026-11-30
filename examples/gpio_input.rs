#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut led = board.led;
    let mut button = board.button;

    loop {
        led.set(button.is_pressed());
        delay_ms(10).await;
    }
}
