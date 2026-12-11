//! Declarative definitions of NUCODE products, with validation.
//!
//! The crate separates *what a product is* ([`Class`]) from *what Rust can do with it*
//! ([`Support`]). Facts are sourced; every [`Product`] lists its `sources`.
//! LEDs, buttons and peripheral maps are optional: a bare module has none.
#![no_std]
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), allow(unused))]

#[cfg(feature = "std")]
extern crate std;

mod catalog;
mod validate;

#[cfg(feature = "std")]
pub mod emit;

use core::fmt;

pub use catalog::PRODUCTS;
pub use validate::{validate, validate_all, ValidationError};

/// What kind of thing a product is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    /// Bare MCU module without required onboard peripherals.
    McuModule,
    /// Development kit built around an MCU module or chip.
    DevelopmentBoard,
    /// Radio transceiver module that needs a host MCU.
    RfTransceiver,
    /// Linux-class system-on-module (application processor).
    LinuxSom,
    /// Programmer, adapter or sensor board.
    Accessory,
}

/// MCU family, which selects the HAL and pin naming.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Nrf52,
    Nrf53,
    Nrf91,
    Nrf54L,
    Nrf54Lm,
    Stm32F4,
    Rtl8720,
}

impl Family {
    /// Whether pin names are `P<port>.<pin>` (Nordic) or `P<letter><pin>` (STM32).
    pub const fn lettered_ports(self) -> bool {
        matches!(self, Family::Stm32F4)
    }
}

/// CPU architecture and the matching Rust target triple.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arch {
    CortexM4F,
    CortexM33,
}

impl Arch {
    pub const fn rust_target(self) -> &'static str {
        match self {
            Arch::CortexM4F => "thumbv7em-none-eabihf",
            Arch::CortexM33 => "thumbv8m.main-none-eabihf",
        }
    }
}

/// A GPIO pin: port index and pin number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin {
    pub port: u8,
    pub pin: u8,
}

/// Displays a pin as its Rust identifier in the family's HAL (`P0_13`, `PC13`).
pub struct PinIdent(pub Family, pub Pin);

impl fmt::Display for PinIdent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Pin { port, pin } = self.1;
        if self.0.lettered_ports() {
            write!(f, "P{}{}", (b'A' + port) as char, pin)
        } else {
            write!(f, "P{port}_{pin:02}")
        }
    }
}

/// Evidence level. Nothing is `HardwareVerified` without physical testing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    HardwareVerified,
    CompileVerified,
    Implemented,
    Experimental,
}

/// Whether and how Rust supports a product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Supported(Status),
    /// Support is not possible yet; the reason names the missing information.
    Blocked(&'static str),
    /// The product is not an MCU target; the reason says how to integrate it instead.
    NotApplicable(&'static str),
}

/// The pins that exist on one port, as a bit mask (bit n = pin n).
#[derive(Clone, Copy, Debug)]
pub struct PortDef {
    pub port: u8,
    pub mask: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct MemoryRegion {
    pub name: &'static str,
    pub origin: u32,
    pub length: u32,
}

/// The Rust HAL crate and features that drive an MCU.
#[derive(Clone, Copy, Debug)]
pub struct Hal {
    pub krate: &'static str,
    pub version: &'static str,
    pub features: &'static [&'static str],
}

/// An MCU: everything that is independent of the board it sits on.
#[derive(Clone, Copy, Debug)]
pub struct Mcu {
    pub part: &'static str,
    pub family: Family,
    pub arch: Arch,
    pub ports: &'static [PortDef],
    pub memory: &'static [MemoryRegion],
    pub probe_rs_chip: Option<&'static str>,
    pub hal: Hal,
    pub sources: &'static [&'static str],
}

impl Mcu {
    pub fn has_pin(&self, pin: Pin) -> bool {
        self.ports
            .iter()
            .any(|p| p.port == pin.port && pin.pin < 32 && p.mask >> pin.pin & 1 == 1)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    ActiveHigh,
    ActiveLow,
    /// The sources do not say which level turns the component on.
    Unverified,
}

/// A named onboard pin (LED or button).
#[derive(Clone, Copy, Debug)]
pub struct Named {
    pub name: &'static str,
    pub pin: Pin,
    pub polarity: Polarity,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeripheralKind {
    Uart,
    I2c,
    Spi,
}

/// A bus instance and the pins it is wired to on this product.
#[derive(Clone, Copy, Debug)]
pub struct PeripheralMap {
    /// Field name in the generated `Board` struct.
    pub name: &'static str,
    pub kind: PeripheralKind,
    /// Instance type name in the HAL crate (for example `TWISPI0`).
    pub hal_instance: &'static str,
    /// Signal name and pin, for example `("TX", P0.06)`.
    pub signals: &'static [(&'static str, Pin)],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlashKind {
    /// Debug probe over SWD (probe-rs).
    Swd,
    /// UF2 mass-storage bootloader; `family_id` is the UF2 family.
    Uf2 { family_id: u32 },
    /// USB DFU (dfu-util).
    Dfu,
    /// Copy an Intel HEX file to a mass-storage drive exposed by the onboard probe.
    DragDropHex,
}

#[derive(Clone, Copy, Debug)]
pub struct FlashMethod {
    pub kind: FlashKind,
    /// Human-readable instruction, including how to enter the mode.
    pub note: &'static str,
    /// Text expected in the device's identification (UF2 `Board-ID`, drive label).
    pub identifier: Option<&'static str>,
}

#[derive(Clone, Copy, Debug)]
pub struct Product {
    pub id: &'static str,
    pub name: &'static str,
    pub class: Class,
    pub mcu: Option<&'static Mcu>,
    /// Application memory when it differs from the MCU's (bootloader regions removed).
    pub app_memory: Option<&'static [MemoryRegion]>,
    /// Flash window reserved for user data; carved out of the end of application FLASH.
    pub storage: Option<MemoryRegion>,
    pub leds: &'static [Named],
    pub buttons: &'static [Named],
    pub peripherals: &'static [PeripheralMap],
    pub flash_methods: &'static [FlashMethod],
    pub support: Support,
    pub sources: &'static [&'static str],
    /// HAL cargo features this board needs beyond the MCU's (for example NFC pins as GPIO).
    pub extra_hal_features: &'static [&'static str],
    pub notes: &'static str,
}

impl Product {
    /// Looks up a product by id, ignoring `-`, `_` and case.
    pub fn find(id: &str) -> Option<&'static Product> {
        PRODUCTS.iter().copied().find(|p| norm(p.id).eq(norm(id)))
    }

    /// Application memory map used for linking.
    pub fn memory(&self) -> &'static [MemoryRegion] {
        self.app_memory
            .or(self.mcu.map(|m| m.memory))
            .unwrap_or(&[])
    }

    pub fn is_buildable(&self) -> bool {
        matches!(self.support, Support::Supported(_)) && self.mcu.is_some()
    }
}

fn norm(s: &str) -> impl Iterator<Item = u8> + '_ {
    s.bytes()
        .filter(|b| *b != b'-' && *b != b'_')
        .map(|b| b.to_ascii_lowercase())
}
