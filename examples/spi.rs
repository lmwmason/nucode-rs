//! Sends bytes over SPI and logs what comes back; wire MOSI to MISO for a loopback test.
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::spim;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let (mut spi, _cs) = board.spi.open(spim::Config::default());

    let tx = [0xDE, 0xAD, 0xBE, 0xEF];
    loop {
        let mut rx = [0u8; 4];
        spi.transfer(&mut rx, &tx).await.unwrap();
        defmt::info!("sent {:x} received {:x}", tx, rx);
        delay_ms(1000).await;
    }
}
