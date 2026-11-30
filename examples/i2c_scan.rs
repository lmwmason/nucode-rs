#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::twim;
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut i2c = board.i2c.open(twim::Config::default());

    for address in 0x08u8..0x78 {
        if i2c.write(address, &[]).await.is_ok() {
            defmt::info!("device at {:#04x}", address);
        }
    }
    defmt::info!("scan done");
}
