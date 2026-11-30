//! Checks that the committed, generated SDK board modules agree with the board catalog.

use nucode_boards::{Family, PinIdent, Product, PRODUCTS};
use std::fs;
use std::path::PathBuf;

fn module(id: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../nucode/src/boards")
        .join(format!("{id}.rs"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn buildable() -> impl Iterator<Item = &'static Product> {
    PRODUCTS.iter().copied().filter(|p| p.is_buildable())
}

#[test]
fn every_buildable_product_has_a_generated_module_and_no_other_does() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../nucode/src/boards");
    let mut files: Vec<String> = fs::read_dir(dir)
        .unwrap()
        .flatten()
        .filter_map(|e| {
            e.file_name()
                .to_str()
                .and_then(|n| n.strip_suffix(".rs"))
                .map(String::from)
        })
        .filter(|n| n != "mod")
        .collect();
    files.sort();
    let mut ids: Vec<String> = buildable().map(|p| p.id.to_string()).collect();
    ids.sort();
    assert_eq!(files, ids);
}

#[test]
fn leds_and_buttons_use_the_catalog_pins_and_polarity() {
    for p in buildable() {
        let m = module(p.id);
        let family = p.mcu.unwrap().family;
        for (list, ctor) in [(p.leds, "led"), (p.buttons, "button")] {
            for (i, n) in list.iter().enumerate() {
                let field = if i == 0 {
                    ctor.to_string()
                } else {
                    format!("{ctor}{i}")
                };
                let pin = PinIdent(family, n.pin);
                let pol = if n.polarity == nucode_boards::Polarity::ActiveLow {
                    "ActiveLow"
                } else {
                    "ActiveHigh"
                };
                let want = format!("{field}: hal_glue::{ctor}(p.{pin}, Polarity::{pol})");
                assert!(m.contains(&want), "{}: missing `{want}`", p.id);
            }
        }
        assert_eq!(
            m.matches("hal_glue::led(").count(),
            p.leds.len(),
            "{}",
            p.id
        );
        assert_eq!(
            m.matches("hal_glue::button(").count(),
            p.buttons.len(),
            "{}",
            p.id
        );
    }
}

#[test]
fn bus_bundles_use_the_catalog_instances_and_pins() {
    for p in buildable() {
        let m = module(p.id);
        let family = p.mcu.unwrap().family;
        for per in p.peripherals {
            assert!(
                m.contains(&format!("pub {}: ", per.name)),
                "{}: bundle {}",
                p.id,
                per.name
            );
            assert!(
                m.contains(&format!("peripherals::{}>", per.hal_instance)),
                "{}: {}",
                p.id,
                per.hal_instance
            );
            for (_, pin) in per.signals {
                assert!(
                    m.contains(&format!("p.{}", PinIdent(family, *pin))),
                    "{}: {pin:?}",
                    p.id
                );
            }
        }
    }
}

#[test]
fn storage_offset_is_relative_to_the_hal_flash_base_not_the_application_region() {
    for p in buildable() {
        let m = module(p.id);
        let st = p.storage.expect("buildable boards reserve storage");
        let base = if p.mcu.unwrap().family == Family::Stm32F4 {
            0x0800_0000
        } else {
            0
        };
        let want = format!("{:#x}, {:#x})", st.origin - base, st.length);
        assert!(m.contains(&want), "{}: expected `{want}`", p.id);
    }
}

#[test]
fn claimed_peripherals_are_not_left_in_the_free_struct() {
    for p in buildable() {
        let m = module(p.id);
        let free = m
            .split("pub struct Free {")
            .nth(1)
            .unwrap()
            .split("\n}")
            .next()
            .unwrap();
        let family = p.mcu.unwrap().family;
        let mut claimed: Vec<String> = p
            .leds
            .iter()
            .chain(p.buttons)
            .map(|n| PinIdent(family, n.pin).to_string())
            .collect();
        for per in p.peripherals {
            claimed.push(per.hal_instance.to_string());
            claimed.extend(
                per.signals
                    .iter()
                    .map(|(_, pin)| PinIdent(family, *pin).to_string()),
            );
        }
        for c in claimed {
            assert!(
                !free.contains(&format!("pub {c}:")),
                "{}: {c} is both claimed and free",
                p.id
            );
        }
    }
}
