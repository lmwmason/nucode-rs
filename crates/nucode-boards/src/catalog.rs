use crate::{
    Arch, Class, Family, FlashKind, FlashMethod, Hal, Mcu, MemoryRegion, Named, PeripheralKind,
    PeripheralMap, Pin, Polarity, PortDef, Product, Status, Support,
};

const fn p(port: u8, pin: u8) -> Pin {
    Pin { port, pin }
}

const fn led(name: &'static str, pin: Pin) -> Named {
    Named {
        name,
        pin,
        polarity: Polarity::ActiveHigh,
    }
}

const fn button(name: &'static str, pin: Pin) -> Named {
    Named {
        name,
        pin,
        polarity: Polarity::ActiveLow,
    }
}

const fn ports(widths: &'static [PortDef]) -> &'static [PortDef] {
    widths
}

const fn pd(port: u8, width: u8) -> PortDef {
    PortDef {
        port,
        mask: ((1u64 << width) - 1) as u32,
    }
}

const RAM: u32 = 0x2000_0000;

const GITBOOK: &str = "https://nucode.gitbook.io/nuseries/llms.txt";
const ZEPHYR_NU32: &str =
    "https://github.com/zephyrproject-rtos/zephyr/tree/main/boards/nucode/nucode_nu32";
const ZEPHYR_NU40: &str =
    "https://github.com/zephyrproject-rtos/zephyr/tree/main/boards/nucode/nucode_nu40";
const ZEPHYR_NU54: &str =
    "https://github.com/zephyrproject-rtos/zephyr/tree/main/boards/nucode/nucode_nu54";
const NU54DK_DTS: &str = "https://github.com/Nucode01/NU54DK_Zephyr_DTS";
const ARDUINO_BSP: &str = "https://github.com/Nucode01/Adafruit_nRF52_Arduino";
const NU80DK_GUIDE: &str =
    "https://stnucodepublic.blob.core.windows.net/public/NU80DK_StartGuide-ENv1.0.pdf";
const EMBASSY_NRF: &str =
    "https://docs.rs/embassy-nrf/0.11.0 (chip pin lists generated from Nordic SVD)";
const NORDIC_DTS_54L: &str =
    "https://github.com/zephyrproject-rtos/zephyr/blob/main/dts/vendor/nordic/nrf54l_05_10_15.dtsi";
const STM32_METAPAC: &str = "https://docs.rs/stm32-metapac/21.0.0 (stm32f411ce metadata)";

const NU53_PAGE: &str = "https://nucode.gitbook.io/nuseries/modules/nu-53";
const NU95_PAGE: &str = "https://nucode.gitbook.io/nuseries/modules/nu-95";
const NU72_PAGE: &str = "https://nucode.gitbook.io/nuseries/modules/nu-72";

const NRF_FEATURES_52: &[&str] = &["time-driver-rtc1", "gpiote"];

pub static NRF52832: Mcu = Mcu {
    part: "nRF52832",
    family: Family::Nrf52,
    arch: Arch::CortexM4F,
    ports: ports(&[pd(0, 32)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 512 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 64 * 1024,
        },
    ],
    probe_rs_chip: Some("nRF52832_xxAA"),
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf52832", NRF_FEATURES_52[0], NRF_FEATURES_52[1]],
    },
    sources: &[EMBASSY_NRF, "probe-rs 0.32.0 `chip list`"],
};

pub static NRF52840: Mcu = Mcu {
    part: "nRF52840",
    family: Family::Nrf52,
    arch: Arch::CortexM4F,
    ports: ports(&[pd(0, 32), pd(1, 16)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 1024 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 256 * 1024,
        },
    ],
    probe_rs_chip: Some("nRF52840_xxAA"),
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf52840", NRF_FEATURES_52[0], NRF_FEATURES_52[1]],
    },
    sources: &[
        EMBASSY_NRF,
        "https://docs.nordicsemi.com/r/bundle/ps_nrf52840/page/keyfeatures_html5.html",
        "probe-rs 0.32.0 `chip list`",
    ],
};

pub static NRF5340: Mcu = Mcu {
    part: "nRF5340",
    family: Family::Nrf53,
    arch: Arch::CortexM33,
    ports: ports(&[pd(0, 32), pd(1, 16)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 1024 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 512 * 1024,
        },
    ],
    probe_rs_chip: Some("nRF5340_xxAA"),
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf5340-app-s", NRF_FEATURES_52[0], NRF_FEATURES_52[1]],
    },
    sources: &[
        NU53_PAGE,
        EMBASSY_NRF,
        "probe-rs 0.32.0 `chip list` (nRF5340_xxAA)",
    ],
};

pub static NRF9151: Mcu = Mcu {
    part: "nRF9151",
    family: Family::Nrf91,
    arch: Arch::CortexM33,
    ports: ports(&[pd(0, 32)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 1024 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 256 * 1024,
        },
    ],
    probe_rs_chip: Some("nRF9151_xxAA"),
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf9151-s", NRF_FEATURES_52[0], NRF_FEATURES_52[1]],
    },
    sources: &[
        NU95_PAGE,
        EMBASSY_NRF,
        "probe-rs 0.32.0 `chip list` (nRF9151_xxAA)",
    ],
};

pub static NRF54L05: Mcu = Mcu {
    part: "nRF54L05",
    family: Family::Nrf54L,
    arch: Arch::CortexM33,
    ports: ports(&[pd(0, 7), pd(1, 17), pd(2, 11)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 500 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 96 * 1024,
        },
    ],
    probe_rs_chip: None,
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf54l05-app-s", "time-driver-grtc", "gpiote"],
    },
    sources: &[
        NORDIC_DTS_54L,
        EMBASSY_NRF,
        "https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-54",
    ],
};

pub static NRF54L15: Mcu = Mcu {
    part: "nRF54L15",
    family: Family::Nrf54L,
    arch: Arch::CortexM33,
    ports: ports(&[pd(0, 7), pd(1, 17), pd(2, 11)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 1524 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 256 * 1024,
        },
    ],
    probe_rs_chip: Some("nRF54L15"),
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf54l15-app-s", "time-driver-grtc", "gpiote"],
    },
    sources: &[NORDIC_DTS_54L, EMBASSY_NRF, "probe-rs 0.32.0 `chip list`"],
};

pub static NRF54LM20: Mcu = Mcu {
    part: "nRF54LM20B",
    family: Family::Nrf54Lm,
    arch: Arch::CortexM33,
    ports: ports(&[pd(0, 10), pd(1, 32), pd(2, 11), pd(3, 13)]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 2036 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 512 * 1024,
        },
    ],
    probe_rs_chip: Some("nRF54LM20A"),
    hal: Hal {
        krate: "embassy-nrf",
        version: "0.11",
        features: &["nrf54lm20-app-s", "time-driver-grtc", "gpiote"],
    },
    sources: &[
        EMBASSY_NRF,
        "https://nucode.gitbook.io/nuseries/modules/nu-54np",
        "probe-rs 0.32.0 `chip list` (only nRF54LM20A is listed)",
    ],
};

pub static STM32F411CE: Mcu = Mcu {
    part: "STM32F411CE",
    family: Family::Stm32F4,
    arch: Arch::CortexM4F,
    ports: ports(&[
        PortDef {
            port: 0,
            mask: 0xFFFF,
        },
        PortDef {
            port: 1,
            mask: 0xF7FF,
        },
        PortDef {
            port: 2,
            mask: 0xE000,
        },
    ]),
    memory: &[
        MemoryRegion {
            name: "FLASH",
            origin: 0x0800_0000,
            length: 512 * 1024,
        },
        MemoryRegion {
            name: "RAM",
            origin: RAM,
            length: 128 * 1024,
        },
    ],
    probe_rs_chip: Some("STM32F411CE"),
    hal: Hal {
        krate: "embassy-stm32",
        version: "0.6",
        features: &["stm32f411ce", "time-driver-any", "exti"],
    },
    sources: &[STM32_METAPAC, "probe-rs 0.32.0 `chip list`", NU80DK_GUIDE],
};

const SWD_PROBE: FlashMethod = FlashMethod {
    kind: FlashKind::Swd,
    note: "SWD with a CMSIS-DAP or J-Link probe on the SWDIO/SWDCLK pads",
    identifier: None,
};

pub static NU32: Product = Product {
    id: "nu32",
    name: "NUCODE NU-32 module",
    class: Class::McuModule,
    mcu: Some(&NRF52832),
    app_memory: None,
    storage: Some(MemoryRegion {
        name: "STORAGE",
        origin: 0x7C000,
        length: 0x4000,
    }),
    leds: &[],
    buttons: &[],
    peripherals: &[PeripheralMap {
        name: "uart",
        kind: PeripheralKind::Uart,
        hal_instance: "UARTE0",
        signals: &[
            ("TX", p(0, 6)),
            ("RX", p(0, 8)),
            ("RTS", p(0, 5)),
            ("CTS", p(0, 7)),
        ],
    }],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Implemented),
    sources: &[
        ZEPHYR_NU32,
        "https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-32",
    ],
    extra_hal_features: &[],
    notes: "No USB controller. UART0 pins are the Zephyr default, not a documented module pinout.",
};

pub static NU40: Product = Product {
    id: "nu40",
    name: "NUCODE NU-40 module",
    class: Class::McuModule,
    mcu: Some(&NRF52840),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0xFC000, length: 0x4000 }),
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Implemented),
    sources: &["https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-40"],
    extra_hal_features: &[],
    notes: "Bare module: full 1 MB flash from 0x0 is assumed because no bootloader is documented for the module.",
};

pub static NU40_DK: Product = Product {
    id: "nu40dk",
    name: "NUCODE NU-40 DK",
    class: Class::DevelopmentBoard,
    mcu: Some(&NRF52840),
    app_memory: Some(&[
        MemoryRegion { name: "FLASH", origin: 0x1000, length: 0xDF000 },
        MemoryRegion { name: "RAM", origin: RAM, length: 256 * 1024 },
    ]),
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0xDC000, length: 0x4000 }),
    leds: &[led("led0", p(0, 13)), led("led1", p(0, 14)), led("led2", p(0, 15)), led("led3", p(0, 16))],
    buttons: &[button("button0", p(0, 11)), button("button1", p(0, 12)), button("button2", p(0, 24)), button("button3", p(0, 25))],
    peripherals: &[
        PeripheralMap {
            name: "uart",
            kind: PeripheralKind::Uart,
            hal_instance: "UARTE0",
            signals: &[("TX", p(0, 6)), ("RX", p(0, 8)), ("RTS", p(0, 5)), ("CTS", p(0, 7))],
        },
        PeripheralMap {
            name: "uart1",
            kind: PeripheralKind::Uart,
            hal_instance: "UARTE1",
            signals: &[("TX", p(1, 2)), ("RX", p(1, 1))],
        },
        PeripheralMap {
            name: "i2c",
            kind: PeripheralKind::I2c,
            hal_instance: "TWISPI0",
            signals: &[("SDA", p(0, 26)), ("SCL", p(0, 27))],
        },
        PeripheralMap {
            name: "spi",
            kind: PeripheralKind::Spi,
            hal_instance: "TWISPI1",
            signals: &[("SCK", p(0, 31)), ("MOSI", p(0, 30)), ("MISO", p(1, 8))],
        },
        PeripheralMap {
            name: "spi3",
            kind: PeripheralKind::Spi,
            hal_instance: "SPI3",
            signals: &[("SCK", p(1, 15)), ("MOSI", p(1, 13)), ("MISO", p(1, 14)), ("CS", p(1, 12))],
        },
    ],
    flash_methods: &[
        FlashMethod {
            kind: FlashKind::Uf2 { family_id: 0xADA5_2840 },
            note: "Double-tap RESET, or hold BUTTON0 while connecting USB; a UF2 drive appears",
            identifier: Some("BARAM-NU40"),
        },
        SWD_PROBE,
    ],
    support: Support::Supported(Status::Implemented),
    sources: &[ZEPHYR_NU40, ARDUINO_BSP, "https://nucode.gitbook.io/nuseries/dks-1/nu-40-dk"],
    extra_hal_features: &[],
    notes: "Application region 0x1000..0xE0000 comes from Zephyr's partition map (UF2 bootloader at 0xE0000). The Arduino core instead links at 0x26000 for SoftDevice S140 6.1.1; Rust firmware here uses no SoftDevice. The UF2 family id is from the Arduino BSP's boards.txt. Both I2C1 and SPI1 would use P0.30/P0.31; only SPI1 is mapped, as in Zephyr.",
};

pub static NU54: Product = Product {
    id: "nu54",
    name: "NUCODE NU-54 module (nRF54L05)",
    class: Class::McuModule,
    mcu: Some(&NRF54L05),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0x79000, length: 0x4000 }),
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Experimental),
    sources: &["https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-54"],
    extra_hal_features: &[],
    notes: "Experimental: probe-rs 0.32.0 has no nRF54L05 target, so `cargo nucode flash` needs `--chip` and an unverified substitute.",
};

pub static NU54V: Product = Product {
    id: "nu54v",
    name: "NUCODE NU-54V module (nRF54L15)",
    class: Class::McuModule,
    mcu: Some(&NRF54L15),
    app_memory: None,
    storage: Some(MemoryRegion {
        name: "STORAGE",
        origin: 0x179000,
        length: 0x4000,
    }),
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Implemented),
    sources: &["https://nucode.gitbook.io/nuseries/modules-1/ble-zigbee-thread-module/nu-54"],
    extra_hal_features: &[],
    notes: "",
};

pub static NU54V_DK: Product = Product {
    id: "nu54vdk",
    name: "NUCODE NU-54V DK",
    class: Class::DevelopmentBoard,
    mcu: Some(&NRF54L15),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0x179000, length: 0x4000 }),
    leds: &[led("led0", p(2, 9)), led("led1", p(1, 10)), led("led2", p(2, 7)), led("led3", p(1, 14))],
    buttons: &[button("button0", p(1, 13)), button("button1", p(1, 9)), button("button2", p(1, 8)), button("button3", p(0, 4))],
    peripherals: &[
        PeripheralMap {
            name: "uart",
            kind: PeripheralKind::Uart,
            hal_instance: "SERIAL20",
            signals: &[("TX", p(1, 4)), ("RX", p(1, 5)), ("RTS", p(1, 6)), ("CTS", p(1, 7))],
        },
        PeripheralMap {
            name: "uart30",
            kind: PeripheralKind::Uart,
            hal_instance: "SERIAL30",
            signals: &[("TX", p(0, 0)), ("RX", p(0, 1)), ("RTS", p(0, 2)), ("CTS", p(0, 3))],
        },
        PeripheralMap {
            name: "i2c",
            kind: PeripheralKind::I2c,
            hal_instance: "SERIAL22",
            signals: &[("SDA", p(1, 2)), ("SCL", p(1, 3))],
        },
    ],
    flash_methods: &[
        FlashMethod {
            kind: FlashKind::DragDropHex,
            note: "Copy a .hex file to the onboard DAP drive; switch 1 'DISABLE SWD' must be OFF",
            identifier: Some("N54V2PRE"),
        },
        SWD_PROBE,
    ],
    support: Support::Supported(Status::Implemented),
    sources: &[ZEPHYR_NU54, NU54DK_DTS, "https://nucode.gitbook.io/nuseries/dks/nu-54v-dk"],
    extra_hal_features: &["nfc-pins-as-gpio"],
    notes: "Battery monitor on P1.12 (AIN5) per the NU54DK DTS README. NFCT is disabled by NUCODE to free P1.2/P1.3.",
};

pub static NU54NP: Product = Product {
    id: "nu54np",
    name: "NUCODE NU-54NP module (nRF54LM20B)",
    class: Class::McuModule,
    mcu: Some(&NRF54LM20),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0x1F9000, length: 0x4000 }),
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Experimental),
    sources: &["https://nucode.gitbook.io/nuseries/modules/nu-54np"],
    extra_hal_features: &[],
    notes: "Experimental: embassy-nrf and probe-rs only name nRF54LM20A; whether LM20B is identical is unverified.",
};

pub static NU80_DK: Product = Product {
    id: "nu80dk",
    name: "NUCODE NU-80 DK",
    class: Class::DevelopmentBoard,
    mcu: Some(&STM32F411CE),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0x0806_0000, length: 0x20000 }),
    leds: &[
        Named { name: "led0", pin: p(2, 13), polarity: Polarity::Unverified },
        Named { name: "led1", pin: p(1, 7), polarity: Polarity::Unverified },
    ],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[
        FlashMethod {
            kind: FlashKind::Dfu,
            note: "Hold BOOT0, tap RESET, release BOOT0 (start guide); STM32 system-memory DFU",
            identifier: None,
        },
        FlashMethod { kind: FlashKind::Swd, note: "J-Link on the 10-pin SWD connector", identifier: None },
    ],
    support: Support::Supported(Status::Implemented),
    sources: &[NU80DK_GUIDE, "https://nucode.gitbook.io/nuseries/dks/nu-80-dk"],
    extra_hal_features: &[],
    notes: "MCU and LED pins are from the start guide's STM32CubeMX walkthrough (STM32F411CEU6, PC13 and PB7). The pin layout is an image on the vendor site and the radio wiring to the host MCU is not documented, so no SX1280 bus is mapped. LED polarity is not stated.",
};

macro_rules! blocked {
    ($id:literal, $name:literal, $class:expr, $reason:literal, $src:literal) => {
        Product {
            id: $id,
            name: $name,
            class: $class,
            mcu: None,
            app_memory: None,
            storage: None,
            leds: &[],
            buttons: &[],
            peripherals: &[],
            flash_methods: &[],
            support: Support::Blocked($reason),
            sources: &[$src, GITBOOK],
            extra_hal_features: &[],
            notes: "",
        }
    };
}

pub static NU53: Product = Product {
    id: "nu53",
    name: "NUCODE NU-53 module (nRF5340)",
    class: Class::McuModule,
    mcu: Some(&NRF5340),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0xFC000, length: 0x4000 }),
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Implemented),
    sources: &[NU53_PAGE, "https://nucode.gitbook.io/nuseries/modules/nu53"],
    extra_hal_features: &[],
    notes: "Application core only (1 MB flash, 512 KB RAM per the product page); the 256 KB network core is not programmed and stays in reset, so BLE and 802.15.4 are unavailable. P0.02 and P0.03 are shared with the NFC pads.",
};
pub static NU57: Product = blocked!(
    "nu57",
    "NUCODE NU57 module",
    Class::McuModule,
    "Product page holds no text, only a GitBook file attachment that returns 404; NU57 is not in the module comparison and the docs search finds nothing else",
    "https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu57"
);
pub static NU71: Product = blocked!(
    "nu71",
    "NUCODE NU71 module",
    Class::McuModule,
    "Product page contains only the title; the documentation search returns no other NU71 content",
    "https://nucode.gitbook.io/nuseries/modules-1/wifi-+-ble-combo-module/nu71"
);
pub static NU72: Product = Product {
    id: "nu72",
    name: "NUCODE NU-72 module (Nordic nRF7002 Wi-Fi 6 companion IC)",
    class: Class::RfTransceiver,
    mcu: None,
    app_memory: None,
    storage: None,
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[],
    support: Support::NotApplicable(
        "Wi-Fi 6 companion IC module with no application processor: it needs an external host MCU over SPI or QSPI (pins QSPI_CLK/SS/DATA0-3, HOST_IRQ, BUCK_EN, COEX_*), so there is no firmware to build for it",
    ),
    sources: &[NU72_PAGE, GITBOOK],
    extra_hal_features: &[],
    notes: "Pair it with an nRF53/54 host; an Embassy driver for the nRF7002 is not part of this SDK.",
};
pub static NU87: Product = blocked!(
    "nu87",
    "NUCODE NU-87 module (RTL8720DF)",
    Class::McuModule,
    "MCU confirmed as RTL8720DF (KM4 Cortex-M33 class + KM0 Cortex-M23 class, 4 MB flash), in the public RTL872xD datasheet, with Apache-2.0 register headers in Realtek's hal_realtek. No Rust HAL exists and nothing can be validated without a board (boot path, ROM cut, image packaging); see docs/rtl8720df.md",
    "https://nucode.gitbook.io/nuseries/modules/nu-87"
);
pub static NU87_TINYDK: Product = blocked!(
    "nu87tinydk",
    "NUCODE NU-87 TinyDK",
    Class::DevelopmentBoard,
    "The page has no MCU text and no pin table, only start-guide PDFs; NU-87 TinyDK is presumably an RTL8720DF kit, which has no Rust HAL (see docs/rtl8720df.md)",
    "https://nucode.gitbook.io/nuseries/dks-1/nu-87-tinydk"
);
pub static NU95: Product = Product {
    id: "nu95",
    name: "NUCODE NU-95 module (nRF9151 LTE-M / NB-IoT)",
    class: Class::McuModule,
    mcu: Some(&NRF9151),
    app_memory: None,
    storage: Some(MemoryRegion { name: "STORAGE", origin: 0xFC000, length: 0x4000 }),
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[SWD_PROBE],
    support: Support::Supported(Status::Implemented),
    sources: &[NU95_PAGE, "https://nucode.gitbook.io/nuseries/lte-m-nb-iot/nu95"],
    extra_hal_features: &[],
    notes: "Built as secure-world firmware from address 0 with no bootloader or Nordic modem library, so the LTE modem and GNSS are not usable from this SDK; only the application CPU and its GPIO P0.00 to P0.31 are. Module ordering code NCRC95N01GIS (nRF9151-LACA).",
};

pub static NU80: Product = Product {
    id: "nu80",
    name: "NUCODE NU-80 module (Semtech SX1280)",
    class: Class::RfTransceiver,
    mcu: None,
    app_memory: None,
    storage: None,
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[],
    support: Support::NotApplicable(
        "2.4 GHz transceiver with SPI or UART host interface; drive it from a host MCU with an SX1280 driver crate",
    ),
    sources: &["https://nucode.gitbook.io/nuseries/modules/nu-80"],
    extra_hal_features: &[],
    notes: "",
};

pub static NC_M8P: Product = Product {
    id: "ncm8p",
    name: "NUCODE NC-M8P system-on-module",
    class: Class::LinuxSom,
    mcu: None,
    app_memory: None,
    storage: None,
    leds: &[],
    buttons: &[],
    peripherals: &[],
    flash_methods: &[],
    support: Support::NotApplicable(
        "4x Cortex-A53 + Cortex-M7 Linux-class SoM; not a bare-metal microcontroller target",
    ),
    sources: &["https://nucode.gitbook.io/nuseries/modules/nc-m8p-system-on-module"],
    extra_hal_features: &[],
    notes: "",
};

macro_rules! accessory {
    ($id:literal, $name:literal, $reason:literal, $src:literal) => {
        Product {
            id: $id,
            name: $name,
            class: Class::Accessory,
            mcu: None,
            app_memory: None,
            storage: None,
            leds: &[],
            buttons: &[],
            peripherals: &[],
            flash_methods: &[],
            support: Support::NotApplicable($reason),
            sources: &[$src],
            extra_hal_features: &[],
            notes: "",
        }
    };
}

pub static NU_DAP: Product = accessory!(
    "nudap",
    "NUCODE NU-DAP",
    "Programmer used for NU-54V DK drag-and-drop flashing; not a firmware target",
    "https://nucode.gitbook.io/nuseries/devices/nu-dap"
);
pub static NU_HC: Product = accessory!(
    "nuhc",
    "NUCODE NU-HC",
    "Accessory; the product page gives no function and only a pin-layout image",
    "https://nucode.gitbook.io/nuseries/devices/nu-hc"
);
pub static JTAG_ADAPTER: Product = accessory!(
    "jtagadapter",
    "NUCODE JTAG Adapter",
    "Debug adapter; not a firmware target",
    "https://nucode.gitbook.io/nuseries/devices/jtag-adapter"
);
pub static NU_IMU: Product = accessory!(
    "nuimu",
    "NUCODE NU-IMU (LSM6DS3TR)",
    "I2C/SPI sensor board (I2C 0x6A or 0x6B); use an embedded-hal LSM6DS3 driver on any supported board",
    "https://nucode.gitbook.io/nuseries/devices/nu-imu"
);

pub static PRODUCTS: &[&Product] = &[
    &NU32,
    &NU40,
    &NU40_DK,
    &NU54,
    &NU54V,
    &NU54V_DK,
    &NU54NP,
    &NU80_DK,
    &NU53,
    &NU57,
    &NU71,
    &NU72,
    &NU87,
    &NU87_TINYDK,
    &NU95,
    &NU80,
    &NC_M8P,
    &NU_DAP,
    &NU_HC,
    &JTAG_ADAPTER,
    &NU_IMU,
];
