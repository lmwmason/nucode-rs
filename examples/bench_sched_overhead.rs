//! Measurement firmware: scheduling overhead. Two tasks pass a token back and forth through
//! signals; the DWT cycle counter gives the cost per hand-off, logged over RTT. Cycles divided by
//! the CPU frequency (64 MHz on nRF52, 128 MHz on nRF54L) is the time.
#![no_std]
#![no_main]

use cortex_m::peripheral::DWT;
use defmt_rtt as _;
use embassy_executor::task;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use nucode::prelude::*;
use panic_probe as _;

const ROUNDS: u32 = 20_000;

static PING: Signal<CriticalSectionRawMutex, u32> = Signal::new();
static PONG: Signal<CriticalSectionRawMutex, u32> = Signal::new();

#[task]
async fn echo() {
    loop {
        let n = PING.wait().await;
        PONG.signal(n);
    }
}

#[nucode::main]
async fn main(_board: Board, spawner: Spawner) {
    let mut core = cortex_m::Peripherals::take().unwrap();
    core.DCB.enable_trace();
    core.DWT.enable_cycle_counter();

    spawner.spawn(echo().unwrap());

    let start = DWT::cycle_count();
    for n in 0..ROUNDS {
        PING.signal(n);
        PONG.wait().await;
    }
    let cycles = DWT::cycle_count().wrapping_sub(start);
    defmt::info!(
        "{} round trips took {} cycles ({} per round trip)",
        ROUNDS,
        cycles,
        cycles / ROUNDS
    );
}
