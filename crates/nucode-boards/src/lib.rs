//! Declarative definitions of NUCODE boards, with validation.
//!
//! Every fact here is sourced from the Zephyr board definitions
//! (`boards/nucode/*`) or the NUCODE GitBook. See `docs/hardware-catalog.md`.
#![no_std]

mod data;
mod validate;

pub use data::{BOARDS, NU32, NU40_DK, NU54V_DK};
pub use validate::{validate, ValidationError};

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

/// A GPIO pin: port and number (`P<port>.<pin>`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pin {
    pub port: u8,
    pub pin: u8,
}

/// Evidence level of a capability. Nothing here is `HardwareVerified`
/// until someone has run it on physical hardware.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    HardwareVerified,
    CompileVerified,
    Implemented,
    Experimental,
    BlockedByDocs,
    UnsupportedByHardware,
}

#[derive(Clone, Copy, Debug)]
pub struct MemoryRegion {
    pub name: &'static str,
    pub origin: u32,
    pub length: u32,
}

/// A named pin with an alias used in user code.
#[derive(Clone, Copy, Debug)]
pub struct Named {
    pub name: &'static str,
    pub pin: Pin,
    pub active_low: bool,
}

/// A peripheral instance and the pins it is wired to on this board.
#[derive(Clone, Copy, Debug)]
pub struct PeripheralMap {
    pub peripheral: &'static str,
    pub signals: &'static [(&'static str, Pin)],
}

#[derive(Clone, Copy, Debug)]
pub struct FlashMethod {
    pub name: &'static str,
    pub note: &'static str,
}

#[derive(Clone, Copy, Debug)]
pub struct Board {
    pub id: &'static str,
    pub name: &'static str,
    pub mcu: &'static str,
    pub arch: Arch,
    pub ports: &'static [(u8, u8)],
    pub memory: &'static [MemoryRegion],
    pub leds: &'static [Named],
    pub buttons: &'static [Named],
    pub peripherals: &'static [PeripheralMap],
    pub flash_methods: &'static [FlashMethod],
    pub probe_rs_chip: &'static str,
    pub embassy_nrf_feature: &'static str,
    pub status: Status,
    pub sources: &'static [&'static str],
}

fn norm(s: &str) -> impl Iterator<Item = u8> + '_ {
    s.bytes()
        .filter(|b| *b != b'-' && *b != b'_')
        .map(|b| b.to_ascii_lowercase())
}

impl Board {
    /// Looks up a board by id, ignoring `-` / `_` / case differences.
    pub fn find(id: &str) -> Option<&'static Board> {
        BOARDS.iter().copied().find(|b| norm(b.id).eq(norm(id)))
    }

    /// Whether `pin` exists on this MCU.
    pub fn has_pin(&self, pin: Pin) -> bool {
        self.ports
            .iter()
            .any(|&(p, n)| p == pin.port && pin.pin < n)
    }
}
