#![allow(unused_macros)]
//! Pins used by examples that need pins no onboard component claims.
//! Each choice is a documented module pin (see docs/hardware-catalog.md); confirm it against your wiring.

#[cfg(chip_nrf53)]
macro_rules! spare_pin {
    ($board:expr) => {
        $board.p.P0_04
    };
}
#[cfg(chip_nrf53)]
macro_rules! spare_pin2 {
    ($board:expr) => {
        $board.p.P0_05
    };
}
#[cfg(chip_nrf53)]
macro_rules! spare_pin3 {
    ($board:expr) => {
        $board.p.P0_06
    };
}

#[cfg(chip_nrf91)]
macro_rules! spare_pin {
    ($board:expr) => {
        $board.p.P0_13
    };
}
#[cfg(chip_nrf91)]
macro_rules! spare_pin2 {
    ($board:expr) => {
        $board.p.P0_14
    };
}
#[cfg(chip_nrf91)]
macro_rules! spare_pin3 {
    ($board:expr) => {
        $board.p.P0_15
    };
}

#[cfg(chip_nrf52)]
macro_rules! spare_pin {
    ($board:expr) => {
        $board.p.P0_02
    };
}
#[cfg(chip_nrf52)]
macro_rules! spare_pin2 {
    ($board:expr) => {
        $board.p.P0_03
    };
}
#[cfg(chip_nrf52)]
macro_rules! spare_pin3 {
    ($board:expr) => {
        $board.p.P0_04
    };
}

#[cfg(all(chip_nrf54, not(board_nu54np)))]
macro_rules! spare_pin {
    ($board:expr) => {
        $board.p.P1_11
    };
}
#[cfg(board_nu54np)]
macro_rules! spare_pin {
    ($board:expr) => {
        $board.p.P1_06
    };
}
#[cfg(chip_nrf54)]
macro_rules! spare_pin2 {
    ($board:expr) => {
        $board.p.P2_00
    };
}
#[cfg(chip_nrf54)]
macro_rules! spare_pin3 {
    ($board:expr) => {
        $board.p.P2_01
    };
}
