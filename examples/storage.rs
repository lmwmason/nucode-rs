#![no_std]
#![no_main]

use defmt_rtt as _;
use embedded_storage::nor_flash::{NorFlash, ReadNorFlash};
use nucode::prelude::*;
use panic_probe as _;

#[nucode::main]
async fn main(board: Board) {
    let mut storage = board.storage;

    let mut raw = [0u8; 4];
    storage.read(0, &mut raw).unwrap();
    let boots = if raw == [0xFF; 4] {
        0
    } else {
        u32::from_le_bytes(raw)
    } + 1;

    storage
        .erase(0, <nucode::Storage as NorFlash>::ERASE_SIZE as u32)
        .unwrap();
    storage.write(0, &boots.to_le_bytes()).unwrap();

    storage.read(0, &mut raw).unwrap();
    defmt::info!(
        "boot count {} (region is {} bytes)",
        u32::from_le_bytes(raw),
        storage.capacity()
    );
}
