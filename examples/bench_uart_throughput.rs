//! Measurement firmware: UART transmit throughput. Sends 256 KiB at 1 Mbaud and logs the elapsed
//! time (device-side). Verify on the host that every byte arrived (`dd`/`stty` or a logic analyzer).
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::uarte::{self, Baudrate};
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut config = uarte::Config::default();
    config.baudrate = Baudrate::Baud1m;
    let mut uart = board.uart.open(config);

    let block = [0x55u8; 1024];
    let start = Instant::now();
    for _ in 0..256 {
        uart.write(&block).await.unwrap();
    }
    let ms = start.elapsed().as_millis();
    defmt::info!("sent 262144 bytes in {} ms", ms);
}
