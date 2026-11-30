#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::bind_interrupts;
use nucode::hal::saadc::{self, ChannelConfig, Config, Saadc};
use nucode::prelude::*;
use panic_probe as _;

#[macro_use]
#[path = "spare.rs"]
mod spare;

bind_interrupts!(struct Irqs {
    SAADC => saadc::InterruptHandler;
});

#[nucode::main]
async fn main(board: Board) {
    let channel = ChannelConfig::single_ended(spare_pin!(board));
    let mut adc = Saadc::new(board.p.SAADC, Irqs, Config::default(), [channel]);

    let mut ticker = Ticker::every(Duration::from_millis(500));
    loop {
        let mut sample = [0i16; 1];
        adc.sample(&mut sample).await;
        defmt::info!("adc raw = {}", sample[0]);
        ticker.next().await;
    }
}
