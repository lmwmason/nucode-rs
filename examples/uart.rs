#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::uarte;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut uart = board.uart.open(uarte::Config::default());
    uart.write(b"nucode uart echo\r\n").await.unwrap();

    let mut byte = [0u8; 1];
    loop {
        uart.read(&mut byte).await.unwrap();
        uart.write(&byte).await.unwrap();
    }
}
