#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_time::Delay;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut led = board.led;
    let mut button = board.button;

    loop {
        button.wait_for_press_debounced(&mut Delay, 20).await;
        led.toggle();
        defmt::info!("button pressed, led on: {}", led.is_on());
        button.wait_for_release().await;
    }
}
