//! Shared BLE controller bring-up for the nRF52 boards: starts the Nordic SoftDevice Controller
//! and returns it. Included by `ble_peripheral` and `ble_central`.
//! The controller is Nordic's binary library (LicenseRef-Nordic-5-Clause, nRF devices only),
//! fetched from crates.io by `nrf-sdc-sys`; this repository does not redistribute it.

use embassy_executor::{task, Spawner};
use nrf_sdc::mpsl::{self, MultiprotocolServiceLayer};
use nrf_sdc::{self as sdc, SoftdeviceController};
use nucode::hal::mode::Async;
use nucode::hal::peripherals::RNG;
use nucode::hal::{bind_interrupts, rng};
use nucode::Free;
use static_cell::StaticCell;
use trouble_host::prelude::DefaultPacketPool;
use trouble_host::prelude::PacketPool;

bind_interrupts!(struct Irqs {
    RNG => rng::InterruptHandler<RNG>;
    EGU0_SWI0 => mpsl::LowPrioInterruptHandler;
    CLOCK_POWER => mpsl::ClockInterruptHandler;
    RADIO => mpsl::HighPrioInterruptHandler;
    TIMER0 => mpsl::HighPrioInterruptHandler;
    RTC0 => mpsl::HighPrioInterruptHandler;
});

#[task]
async fn mpsl_task(mpsl: &'static MultiprotocolServiceLayer<'static>) -> ! {
    mpsl.run().await
}

pub fn controller(p: Free, spawner: &Spawner) -> SoftdeviceController<'static> {
    let mpsl_p =
        mpsl::Peripherals::new(p.RTC0, p.TIMER0, p.TEMP, p.PPI_CH19, p.PPI_CH30, p.PPI_CH31);
    let lfclk_cfg = mpsl::raw::mpsl_clock_lfclk_cfg_t {
        source: mpsl::raw::MPSL_CLOCK_LF_SRC_RC as u8,
        rc_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_CTIV as u8,
        rc_temp_ctiv: mpsl::raw::MPSL_RECOMMENDED_RC_TEMP_CTIV as u8,
        accuracy_ppm: mpsl::raw::MPSL_DEFAULT_CLOCK_ACCURACY_PPM as u16,
        skip_wait_lfclk_started: mpsl::raw::MPSL_DEFAULT_SKIP_WAIT_LFCLK_STARTED != 0,
    };
    static MPSL: StaticCell<MultiprotocolServiceLayer> = StaticCell::new();
    let mpsl = MPSL.init(mpsl::MultiprotocolServiceLayer::new(mpsl_p, Irqs, lfclk_cfg).unwrap());
    spawner.spawn(mpsl_task(mpsl).unwrap());

    let sdc_p = sdc::Peripherals::new(
        p.PPI_CH17, p.PPI_CH18, p.PPI_CH20, p.PPI_CH21, p.PPI_CH22, p.PPI_CH23, p.PPI_CH24,
        p.PPI_CH25, p.PPI_CH26, p.PPI_CH27, p.PPI_CH28, p.PPI_CH29,
    );
    static RNG_DRIVER: StaticCell<rng::Rng<Async>> = StaticCell::new();
    let rng = RNG_DRIVER.init(rng::Rng::new(p.RNG, Irqs));
    static MEM: StaticCell<sdc::Mem<6000>> = StaticCell::new();
    let mem = MEM.init(sdc::Mem::new());

    sdc::Builder::new()
        .unwrap()
        .support_adv()
        .support_peripheral()
        .support_scan()
        .support_central()
        .peripheral_count(1)
        .unwrap()
        .central_count(1)
        .unwrap()
        .buffer_cfg(
            DefaultPacketPool::MTU as u16,
            DefaultPacketPool::MTU as u16,
            3,
            3,
        )
        .unwrap()
        .build(sdc_p, rng, mpsl, mem)
        .unwrap()
}
