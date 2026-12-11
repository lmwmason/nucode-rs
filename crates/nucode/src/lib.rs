//! Arduino-style, ownership-safe SDK for NUCODE boards, built on Embassy.
//!
//! Select exactly one board with a cargo feature (`nu40dk`, `nu54vdk`, ...). Then:
//!
//! ```ignore
//! #![no_std]
//! #![no_main]
//! use nucode::prelude::*;
//!
//! #[nucode::main]
//! async fn main(board: Board) {
//!     let mut led = board.led;
//!     loop {
//!         led.toggle();
//!         delay_ms(500).await;
//!     }
//! }
//! ```
//!
//! [`Board`] hands out onboard components (LEDs, buttons, bus bundles) and a [`Free`]
//! struct (`board.p`) with every other native HAL peripheral. A peripheral lives in exactly
//! one place, so the compiler rejects double use. The HAL itself is re-exported as [`hal`].
#![no_std]

#[cfg(not(any(
    feature = "nu32",
    feature = "nu40",
    feature = "nu40dk",
    feature = "nu53",
    feature = "nu54",
    feature = "nu54v",
    feature = "nu54vdk",
    feature = "nu54np",
    feature = "nu80dk",
    feature = "nu95"
)))]
compile_error!(
    "select one board feature, for example `nu40dk`; `cargo nucode new` does this for you"
);

#[cfg(feature = "nrf")]
pub use embassy_nrf as hal;
#[cfg(feature = "stm32")]
pub use embassy_stm32 as hal;

#[cfg(feature = "nrf")]
#[path = "hal_nrf.rs"]
mod hal_glue;
#[cfg(feature = "stm32")]
#[path = "hal_stm32.rs"]
mod hal_glue;

pub use hal_glue::{Button, Led};
#[cfg(feature = "nrf")]
pub use hal_glue::{I2c, Spi, Uart};
pub use nucode_core::{Polarity, Region, RegionError};
pub use nucode_macros::main;

pub mod boards;
mod time;

#[cfg(feature = "irqs")]
use static_cell as _;

pub use boards::selected::{Board, Free, Storage};
pub use time::{delay_ms, delay_us, Duration, Instant, Ticker};

#[doc(hidden)]
pub mod __private {
    pub fn take_board() -> crate::Board {
        crate::Board::take()
    }

    #[cfg(feature = "nrf")]
    pub fn take_board_with(config: embassy_nrf::config::Config) -> crate::Board {
        crate::Board::take_with(config)
    }

    #[cfg(feature = "stm32")]
    pub fn take_board_with(config: embassy_stm32::Config) -> crate::Board {
        crate::Board::take_with(config)
    }
}

/// Everything most programs need.
pub mod prelude {
    pub use crate::{delay_ms, delay_us, Board, Button, Duration, Instant, Led, Polarity, Ticker};
    pub use embassy_executor::Spawner;
}
