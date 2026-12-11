//! Host-side helpers that turn product definitions into build inputs and JSON.

use crate::{Class, FlashKind, PinIdent, Polarity, Product, Status, Support};
use std::fmt::Write as _;
use std::string::String;
use std::{env, fs, path::PathBuf, println};

/// Linker script `MEMORY` block for the product's application memory.
pub fn memory_x(p: &Product) -> String {
    let mut s = String::from("MEMORY\n{\n");
    for m in p.memory() {
        let length = match p.storage {
            Some(st) if m.name == "FLASH" => st.origin - m.origin,
            _ => m.length,
        };
        let _ = writeln!(
            s,
            "  {} : ORIGIN = {:#010x}, LENGTH = {:#x}",
            m.name, m.origin, length
        );
    }
    if let Some(st) = p.storage {
        let _ = writeln!(
            s,
            "  {} : ORIGIN = {:#010x}, LENGTH = {:#x}",
            st.name, st.origin, st.length
        );
    }
    s.push_str("}\n");
    s
}

/// For use from a firmware `build.rs`: writes `memory.x` into `OUT_DIR` and prints the
/// cargo directives that put it, `link.x` and (when `defmt` is true) `defmt.x` on the link line.
pub fn emit_link_config(id: &str, defmt: bool) {
    let p = Product::find(id).unwrap_or_else(|| panic!("unknown NUCODE product `{id}`"));
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by cargo"));
    fs::write(out.join("memory.x"), memory_x(p)).expect("write memory.x");
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rustc-link-arg=-Tlink.x");
    if defmt {
        println!("cargo:rustc-link-arg=-Tdefmt.x");
    }
}

fn esc(s: &str) -> String {
    let mut o = String::new();
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c => o.push(c),
        }
    }
    o
}

pub fn class_name(c: Class) -> &'static str {
    match c {
        Class::McuModule => "mcu-module",
        Class::DevelopmentBoard => "development-board",
        Class::RfTransceiver => "rf-transceiver",
        Class::LinuxSom => "linux-som",
        Class::Accessory => "accessory",
    }
}

pub fn support_name(s: Support) -> &'static str {
    match s {
        Support::Supported(Status::HardwareVerified) => "hardware-verified",
        Support::Supported(Status::CompileVerified) => "compile-verified",
        Support::Supported(Status::Implemented) => "implemented",
        Support::Supported(Status::Experimental) => "experimental",
        Support::Blocked(_) => "blocked",
        Support::NotApplicable(_) => "not-applicable",
    }
}

fn polarity(p: Polarity) -> &'static str {
    match p {
        Polarity::ActiveHigh => "active-high",
        Polarity::ActiveLow => "active-low",
        Polarity::Unverified => "unverified",
    }
}

fn flash_kind(k: FlashKind) -> String {
    match k {
        FlashKind::Swd => "swd".into(),
        FlashKind::Uf2 { family_id } => std::format!("uf2:{family_id:#010x}"),
        FlashKind::Dfu => "dfu".into(),
        FlashKind::DragDropHex => "drag-drop-hex".into(),
    }
}

/// Machine-readable description of one product (stable keys; consumed by tools and CI).
pub fn product_json(p: &Product) -> String {
    let mut o = String::new();
    let _ = write!(
        o,
        "{{\"id\":\"{}\",\"name\":\"{}\",\"class\":\"{}\",\"support\":\"{}\"",
        p.id,
        esc(p.name),
        class_name(p.class),
        support_name(p.support)
    );
    if let Support::Blocked(r) | Support::NotApplicable(r) = p.support {
        let _ = write!(o, ",\"reason\":\"{}\"", esc(r));
    }
    match p.mcu {
        Some(m) => {
            let _ = write!(
                o,
                ",\"mcu\":\"{}\",\"target\":\"{}\",\"hal\":\"{}\"",
                m.part,
                m.arch.rust_target(),
                m.hal.krate
            );
            match m.probe_rs_chip {
                Some(c) => {
                    let _ = write!(o, ",\"probe_rs_chip\":\"{c}\"");
                }
                None => o.push_str(",\"probe_rs_chip\":null"),
            }
            o.push_str(",\"memory\":[");
            for (i, r) in p.memory().iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                let _ = write!(
                    o,
                    "{{\"name\":\"{}\",\"origin\":{},\"length\":{}}}",
                    r.name, r.origin, r.length
                );
            }
            o.push(']');
            if let Some(st) = p.storage {
                let _ = write!(
                    o,
                    ",\"storage\":{{\"origin\":{},\"length\":{}}}",
                    st.origin, st.length
                );
            }
            for (key, list) in [("leds", p.leds), ("buttons", p.buttons)] {
                let _ = write!(o, ",\"{key}\":[");
                for (i, n) in list.iter().enumerate() {
                    if i > 0 {
                        o.push(',');
                    }
                    let _ = write!(
                        o,
                        "{{\"name\":\"{}\",\"pin\":\"{}\",\"polarity\":\"{}\"}}",
                        n.name,
                        PinIdent(m.family, n.pin),
                        polarity(n.polarity)
                    );
                }
                o.push(']');
            }
            o.push_str(",\"peripherals\":[");
            for (i, per) in p.peripherals.iter().enumerate() {
                if i > 0 {
                    o.push(',');
                }
                let kind = match per.kind {
                    crate::PeripheralKind::Uart => "uart",
                    crate::PeripheralKind::I2c => "i2c",
                    crate::PeripheralKind::Spi => "spi",
                };
                let _ = write!(
                    o,
                    "{{\"name\":\"{}\",\"kind\":\"{kind}\",\"instance\":\"{}\",\"signals\":{{",
                    per.name, per.hal_instance
                );
                for (j, (sig, pin)) in per.signals.iter().enumerate() {
                    if j > 0 {
                        o.push(',');
                    }
                    let _ = write!(o, "\"{sig}\":\"{}\"", PinIdent(m.family, *pin));
                }
                o.push_str("}}");
            }
            o.push(']');
        }
        None => o.push_str(",\"mcu\":null"),
    }
    o.push_str(",\"flash_methods\":[");
    for (i, f) in p.flash_methods.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "\"{}\"", flash_kind(f.kind));
    }
    o.push_str("],\"sources\":[");
    for (i, s) in p.sources.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        let _ = write!(o, "\"{}\"", esc(s));
    }
    o.push_str("]}");
    o
}

/// JSON array of every product.
pub fn catalog_json() -> String {
    let mut o = String::from("[");
    for (i, p) in crate::PRODUCTS.iter().enumerate() {
        if i > 0 {
            o.push(',');
        }
        o.push_str(&product_json(p));
    }
    o.push(']');
    o
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_x_lists_application_region() {
        let m = memory_x(Product::find("nu40dk").unwrap());
        assert!(m.contains("FLASH : ORIGIN = 0x00001000, LENGTH = 0xdb000"));
        assert!(m.contains("RAM : ORIGIN = 0x20000000, LENGTH = 0x40000"));
    }

    #[test]
    fn storage_is_carved_from_the_end_of_flash() {
        let m = memory_x(Product::find("nu40dk").unwrap());
        assert!(
            m.contains("FLASH : ORIGIN = 0x00001000, LENGTH = 0xdb000"),
            "{m}"
        );
        assert!(
            m.contains("STORAGE : ORIGIN = 0x000dc000, LENGTH = 0x4000"),
            "{m}"
        );
        let stm = memory_x(Product::find("nu80dk").unwrap());
        assert!(
            stm.contains("FLASH : ORIGIN = 0x08000000, LENGTH = 0x60000")
                && stm.contains("STORAGE : ORIGIN = 0x08060000")
        );
    }

    #[test]
    fn module_json_has_empty_led_list() {
        let j = product_json(Product::find("nu40").unwrap());
        assert!(j.contains("\"leds\":[]") && j.contains("\"support\":\"implemented\""));
    }

    #[test]
    fn blocked_product_json_carries_reason() {
        let j = product_json(Product::find("nu57").unwrap());
        assert!(
            j.contains("\"support\":\"blocked\"")
                && j.contains("\"reason\":")
                && j.contains("\"mcu\":null")
        );
    }

    #[test]
    fn catalog_json_is_balanced() {
        let j = catalog_json();
        assert_eq!(j.matches('{').count(), j.matches('}').count());
        assert_eq!(j.matches('[').count(), j.matches(']').count());
    }
}
