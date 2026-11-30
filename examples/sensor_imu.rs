//! Reads an NU-IMU (LSM6DS3TR) on the board's I2C bus.
//! Register addresses are those of the LSM6DS3 family: WHO_AM_I 0x0F, CTRL1_XL 0x10, OUTX_L_XL 0x28.
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::twim;
use nucode::prelude::*;
use panic_probe as _;

const ADDRESS: u8 = 0x6A;
const WHO_AM_I: u8 = 0x0F;
const CTRL1_XL: u8 = 0x10;
const OUTX_L_XL: u8 = 0x28;

#[nucode::main]
async fn main(board: Board) {
    let mut i2c = board.i2c.open(twim::Config::default());

    let mut id = [0u8];
    match i2c.write_read(ADDRESS, &[WHO_AM_I], &mut id).await {
        Ok(()) => defmt::info!("WHO_AM_I = {:#04x}", id[0]),
        Err(e) => {
            defmt::error!("no IMU at {:#04x}: {}", ADDRESS, e);
            return;
        }
    }

    i2c.write(ADDRESS, &[CTRL1_XL, 0x40]).await.unwrap();

    let mut ticker = Ticker::every(Duration::from_millis(100));
    loop {
        let mut raw = [0u8; 6];
        i2c.write_read(ADDRESS, &[OUTX_L_XL], &mut raw)
            .await
            .unwrap();
        let axis = |i: usize| i16::from_le_bytes([raw[i], raw[i + 1]]);
        defmt::info!("accel raw x={} y={} z={}", axis(0), axis(2), axis(4));
        ticker.next().await;
    }
}
