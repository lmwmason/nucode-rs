//! USB CDC-ACM serial port that echoes what the host sends. The USB VID/PID below is the
//! pid.codes test pair (0x1209:0x0001), suitable for development only.
#![no_std]
#![no_main]

use defmt_rtt as _;
use embassy_futures::join::join;
use embassy_usb::class::cdc_acm::{CdcAcmClass, State};
use embassy_usb::Builder;
use nucode::hal::config::{Config, HfclkSource};
use nucode::hal::usb::vbus_detect::HardwareVbusDetect;
use nucode::hal::usb::Driver;
use nucode::hal::{bind_interrupts, peripherals, usb};
use nucode::prelude::*;
use panic_probe as _;
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
    USBD => usb::InterruptHandler<peripherals::USBD>;
    CLOCK_POWER => usb::vbus_detect::InterruptHandler;
});

fn usb_config() -> Config {
    let mut config = Config::default();
    config.hfclk_source = HfclkSource::ExternalXtal;
    config
}

#[nucode::main(config = usb_config())]
async fn main(board: Board) {
    let driver = Driver::new(board.p.USBD, Irqs, HardwareVbusDetect::new(Irqs));

    let mut usb_config = embassy_usb::Config::new(0x1209, 0x0001);
    usb_config.manufacturer = Some("nucode-rs");
    usb_config.product = Some("NUCODE serial echo");
    usb_config.max_power = 100;
    usb_config.max_packet_size_0 = 64;

    static CONFIG_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static BOS_DESC: StaticCell<[u8; 256]> = StaticCell::new();
    static CONTROL_BUF: StaticCell<[u8; 64]> = StaticCell::new();
    static STATE: StaticCell<State> = StaticCell::new();

    let mut builder = Builder::new(
        driver,
        usb_config,
        CONFIG_DESC.init([0; 256]),
        BOS_DESC.init([0; 256]),
        &mut [],
        CONTROL_BUF.init([0; 64]),
    );
    let mut class = CdcAcmClass::new(&mut builder, STATE.init(State::new()), 64);
    let mut usb = builder.build();

    let device = usb.run();
    let echo = async {
        loop {
            class.wait_connection().await;
            let mut buf = [0u8; 64];
            while let Ok(n) = class.read_packet(&mut buf).await {
                if class.write_packet(&buf[..n]).await.is_err() {
                    break;
                }
            }
        }
    };
    join(device, echo).await;
}
