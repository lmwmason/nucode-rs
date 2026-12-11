#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::wdt::{Config, HaltConfig, SleepConfig, Watchdog};
use nucode::prelude::*;
use panic_probe as _;

#[cfg(any(chip_nrf52, chip_nrf91))]
macro_rules! wdt_instance {
    ($board:expr) => {
        $board.p.WDT
    };
}
#[cfg(any(chip_nrf53, chip_nrf54))]
macro_rules! wdt_instance {
    ($board:expr) => {
        $board.p.WDT0
    };
}

#[nucode::main]
async fn main(board: Board) {
    let mut config = Config::default();
    config.timeout_ticks = 32768 * 3;
    config.action_during_sleep = SleepConfig::Run;
    config.action_during_debug_halt = HaltConfig::Pause;
    let Ok((_wdt, [mut handle])) = Watchdog::try_new(wdt_instance!(board), config) else {
        defmt::warn!("watchdog already running and cannot be reconfigured");
        return;
    };

    for _ in 0..10 {
        defmt::info!("feeding watchdog");
        handle.pet();
        delay_ms(1000).await;
    }
    defmt::warn!("stopping feeding; the chip resets in about 3 s");
    loop {
        delay_ms(1000).await;
    }
}
