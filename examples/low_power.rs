//! Wakes once every 30 s. Between wake-ups the executor sleeps the CPU (WFE) and only the
//! RTC/GRTC timer runs. On nRF52 boards the DC/DC converter is enabled to cut active current.
#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::config::Config;
use nucode::prelude::*;
use panic_probe as _;

fn low_power_config() -> Config {
    #[allow(unused_mut)]
    let mut config = Config::default();
    #[cfg(chip_nrf52)]
    {
        config.dcdc.reg1 = true;
    }
    config
}

#[nucode::main(config = low_power_config())]
async fn main(_board: Board) {
    loop {
        defmt::info!("measuring");
        delay_ms(30_000).await;
    }
}
