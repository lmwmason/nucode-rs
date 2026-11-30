use crate::{Arch, Board, FlashMethod, MemoryRegion, Named, PeripheralMap, Pin, Status};

const fn p(port: u8, pin: u8) -> Pin {
    Pin { port, pin }
}

const fn led(name: &'static str, pin: Pin) -> Named {
    Named {
        name,
        pin,
        active_low: false,
    }
}

const fn button(name: &'static str, pin: Pin) -> Named {
    Named {
        name,
        pin,
        active_low: true,
    }
}

const ZEPHYR_NU32: &str =
    "https://github.com/zephyrproject-rtos/zephyr/tree/main/boards/nucode/nucode_nu32";
const ZEPHYR_NU40: &str =
    "https://github.com/zephyrproject-rtos/zephyr/tree/main/boards/nucode/nucode_nu40";
const ZEPHYR_NU54: &str =
    "https://github.com/zephyrproject-rtos/zephyr/tree/main/boards/nucode/nucode_nu54";
const GITBOOK: &str = "https://nucode.gitbook.io/nuseries/llms.txt";

/// NU-32 module (nRF52832). Module only: no onboard LEDs or buttons are documented.
pub static NU32: Board = Board {
    id: "nu32",
    name: "NUCODE NU-32",
    mcu: "nRF52832",
    arch: Arch::CortexM4F,
    ports: &[(0, 32)],
    memory: &[
        MemoryRegion { name: "FLASH", origin: 0x0000_0000, length: 512 * 1024 },
        MemoryRegion { name: "RAM", origin: 0x2000_0000, length: 64 * 1024 },
    ],
    leds: &[],
    buttons: &[],
    peripherals: &[PeripheralMap {
        peripheral: "UARTE0",
        signals: &[("TX", p(0, 6)), ("RX", p(0, 8)), ("RTS", p(0, 5)), ("CTS", p(0, 7))],
    }],
    flash_methods: &[FlashMethod {
        name: "swd",
        note: "No USB controller; program over SWD (SWDIO/SWDCLK pads) with a CMSIS-DAP or J-Link probe",
    }],
    probe_rs_chip: "nRF52832_xxAA",
    embassy_nrf_feature: "nrf52832",
    status: Status::Implemented,
    sources: &[ZEPHYR_NU32, GITBOOK],
};

/// NU-40 DK (nRF52840) with the onboard UF2 bootloader.
pub static NU40_DK: Board = Board {
    id: "nu40dk",
    name: "NUCODE NU-40 DK",
    mcu: "nRF52840",
    arch: Arch::CortexM4F,
    ports: &[(0, 32), (1, 16)],
    memory: &[
        // Application region between the MBR (0x0..0x1000) and the UF2 bootloader (0xE0000).
        MemoryRegion { name: "FLASH", origin: 0x0000_1000, length: 0xDF000 },
        MemoryRegion { name: "RAM", origin: 0x2000_0000, length: 256 * 1024 },
    ],
    leds: &[
        led("led0", p(0, 13)),
        led("led1", p(0, 14)),
        led("led2", p(0, 15)),
        led("led3", p(0, 16)),
    ],
    buttons: &[
        button("button0", p(0, 11)),
        button("button1", p(0, 12)),
        button("button2", p(0, 24)),
        button("button3", p(0, 25)),
    ],
    peripherals: &[
        PeripheralMap {
            peripheral: "UARTE0",
            signals: &[("TX", p(0, 6)), ("RX", p(0, 8)), ("RTS", p(0, 5)), ("CTS", p(0, 7))],
        },
        PeripheralMap { peripheral: "UARTE1", signals: &[("TX", p(1, 2)), ("RX", p(1, 1))] },
        PeripheralMap { peripheral: "TWIM0", signals: &[("SDA", p(0, 26)), ("SCL", p(0, 27))] },
        PeripheralMap {
            peripheral: "SPIM1",
            signals: &[("SCK", p(0, 31)), ("MOSI", p(0, 30)), ("MISO", p(1, 8))],
        },
        PeripheralMap {
            peripheral: "SPIM3",
            signals: &[("SCK", p(1, 15)), ("MOSI", p(1, 13)), ("MISO", p(1, 14)), ("CS", p(1, 12))],
        },
    ],
    flash_methods: &[
        FlashMethod {
            name: "uf2",
            note: "Double-tap RESET (or hold BUTTON0 while connecting USB); mounts as drive with board id BARAM-NU40",
        },
        FlashMethod { name: "swd", note: "J-Link or pyOCD (Zephyr runners); probe-rs untested" },
    ],
    probe_rs_chip: "nRF52840_xxAA",
    embassy_nrf_feature: "nrf52840",
    status: Status::Implemented,
    sources: &[ZEPHYR_NU40, GITBOOK],
};

/// NU-54V DK (nRF54L15, application core) with an onboard CMSIS-DAP probe.
pub static NU54V_DK: Board = Board {
    id: "nu54vdk",
    name: "NUCODE NU-54V DK",
    mcu: "nRF54L15",
    arch: Arch::CortexM33,
    ports: &[(0, 5), (1, 16), (2, 11)],
    memory: &[
        MemoryRegion { name: "FLASH", origin: 0x0000_0000, length: 1524 * 1024 },
        MemoryRegion { name: "RAM", origin: 0x2000_0000, length: 256 * 1024 },
    ],
    leds: &[
        led("led0", p(2, 9)),
        led("led1", p(1, 10)),
        led("led2", p(2, 7)),
        led("led3", p(1, 14)),
    ],
    buttons: &[
        button("button0", p(1, 13)),
        button("button1", p(1, 9)),
        button("button2", p(1, 8)),
        button("button3", p(0, 4)),
    ],
    peripherals: &[
        PeripheralMap {
            peripheral: "UARTE20",
            signals: &[("TX", p(1, 4)), ("RX", p(1, 5)), ("RTS", p(1, 6)), ("CTS", p(1, 7))],
        },
        PeripheralMap {
            peripheral: "UARTE30",
            signals: &[("TX", p(0, 0)), ("RX", p(0, 1)), ("RTS", p(0, 2)), ("CTS", p(0, 3))],
        },
        PeripheralMap { peripheral: "TWIM22", signals: &[("SDA", p(1, 2)), ("SCL", p(1, 3))] },
    ],
    flash_methods: &[
        FlashMethod {
            name: "dap-drag-drop",
            note: "Copy a .hex file to the onboard DAP drive (N54V2PRE); switch 1 'DISABLE SWD' must be OFF",
        },
        FlashMethod { name: "pyocd", note: "Onboard CMSIS-DAP; Zephyr default runner" },
        FlashMethod { name: "jlink", note: "External J-Link with switch 1 'DISABLE SWD' ON" },
    ],
    probe_rs_chip: "nRF54L15",
    embassy_nrf_feature: "nrf54l15-app-s",
    status: Status::Implemented,
    sources: &[
        ZEPHYR_NU54,
        "https://github.com/Nucode01/NU54DK_Zephyr_DTS",
        "https://nucode.gitbook.io/nuseries/dks/nu-54v-dk",
    ],
};

pub static BOARDS: &[&Board] = &[&NU32, &NU40_DK, &NU54V_DK];
