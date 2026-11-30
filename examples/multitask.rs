#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_executor::task;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::channel::Channel;
use nucode::prelude::*;
use panic_probe as _;

static BLINKS: Channel<CriticalSectionRawMutex, u32, 4> = Channel::new();

#[task]
async fn blink(mut led: Led, period_ms: u64) {
    let mut count = 0u32;
    loop {
        led.toggle();
        count += 1;
        BLINKS.send(count).await;
        delay_ms(period_ms).await;
    }
}

#[task]
async fn report() {
    loop {
        let n = BLINKS.receive().await;
        defmt::info!("led toggled {} times", n);
    }
}

#[nucode::main]
async fn main(board: Board, spawner: Spawner) {
    spawner.spawn(blink(board.led, 500).unwrap());
    spawner.spawn(report().unwrap());
}
