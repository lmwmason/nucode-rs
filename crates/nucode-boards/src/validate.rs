use crate::{Class, Pin, Product, Support, PRODUCTS};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationError {
    PinOutOfRange {
        what: &'static str,
        pin: Pin,
    },
    PinConflict {
        first: &'static str,
        second: &'static str,
        pin: Pin,
    },
    DuplicateName(&'static str),
    EmptyMemory,
    MemoryOverlap(&'static str, &'static str),
    MemoryOutsideMcu(&'static str),
    StorageOutsideFlash,
    StorageWithoutMcu,
    OnboardWithoutMcu,
    SupportedWithoutMcu,
    SupportedWithoutFlashMethod,
    MissingSources,
    ReasonMissing,
    ClassForbidsMcu,
    DuplicateId(&'static str),
}

const MAX_USES: usize = 96;

fn check_names(names: &[&'static str]) -> Result<(), ValidationError> {
    for (i, a) in names.iter().enumerate() {
        if names[i + 1..].contains(a) {
            return Err(ValidationError::DuplicateName(a));
        }
    }
    Ok(())
}

/// Checks the internal consistency of one product definition.
pub fn validate(b: &Product) -> Result<(), ValidationError> {
    if b.sources.is_empty() {
        return Err(ValidationError::MissingSources);
    }
    match b.support {
        Support::Blocked(r) | Support::NotApplicable(r) if r.is_empty() => {
            return Err(ValidationError::ReasonMissing)
        }
        _ => {}
    }
    let Some(mcu) = b.mcu else {
        if b.storage.is_some() {
            return Err(ValidationError::StorageWithoutMcu);
        }
        if !b.leds.is_empty() || !b.buttons.is_empty() || !b.peripherals.is_empty() {
            return Err(ValidationError::OnboardWithoutMcu);
        }
        if matches!(b.support, Support::Supported(_)) {
            return Err(ValidationError::SupportedWithoutMcu);
        }
        return Ok(());
    };
    if matches!(
        b.class,
        Class::LinuxSom | Class::RfTransceiver | Class::Accessory
    ) {
        return Err(ValidationError::ClassForbidsMcu);
    }
    if matches!(b.support, Support::Supported(_)) && b.flash_methods.is_empty() {
        return Err(ValidationError::SupportedWithoutFlashMethod);
    }

    let mem = b.memory();
    if mem.is_empty() || mem.iter().any(|m| m.length == 0) {
        return Err(ValidationError::EmptyMemory);
    }
    for (i, a) in mem.iter().enumerate() {
        let a_end = a.origin as u64 + a.length as u64;
        let inside = mcu.memory.iter().any(|m| {
            a.origin >= m.origin && a_end <= m.origin as u64 + m.length as u64 && m.name == a.name
        });
        if !inside {
            return Err(ValidationError::MemoryOutsideMcu(a.name));
        }
        for c in &mem[i + 1..] {
            let c_end = c.origin as u64 + c.length as u64;
            if (a.origin as u64) < c_end && (c.origin as u64) < a_end {
                return Err(ValidationError::MemoryOverlap(a.name, c.name));
            }
        }
    }

    if let Some(st) = b.storage {
        let inside = mem.iter().any(|m| {
            m.name == "FLASH"
                && st.length > 0
                && st.origin > m.origin
                && st.origin as u64 + st.length as u64 <= m.origin as u64 + m.length as u64
        });
        if !inside {
            return Err(ValidationError::StorageOutsideFlash);
        }
    }

    let mut names = [""; 32];
    let mut n = 0;
    for x in b.leds.iter().chain(b.buttons) {
        if !mcu.has_pin(x.pin) {
            return Err(ValidationError::PinOutOfRange {
                what: x.name,
                pin: x.pin,
            });
        }
        names[n] = x.name;
        n += 1;
    }
    for per in b.peripherals {
        names[n] = per.name;
        n += 1;
    }
    check_names(&names[..n])?;

    let mut used: [Option<(&'static str, Pin)>; MAX_USES] = [None; MAX_USES];
    let mut count = 0;
    for per in b.peripherals {
        for &(_, pin) in per.signals {
            if !mcu.has_pin(pin) {
                return Err(ValidationError::PinOutOfRange {
                    what: per.name,
                    pin,
                });
            }
            if let Some((first, _)) = used[..count].iter().flatten().find(|(_, q)| *q == pin) {
                return Err(ValidationError::PinConflict {
                    first,
                    second: per.name,
                    pin,
                });
            }
            used[count] = Some((per.name, pin));
            count += 1;
        }
    }
    Ok(())
}

/// Validates every built-in product and checks ids are unique.
pub fn validate_all() -> Result<(), (&'static str, ValidationError)> {
    for (i, p) in PRODUCTS.iter().enumerate() {
        validate(p).map_err(|e| (p.id, e))?;
        if PRODUCTS[i + 1..].iter().any(|q| q.id == p.id) {
            return Err((p.id, ValidationError::DuplicateId(p.id)));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{NU32, NU40_DK, NU80, NU80_DK, NU87};
    use crate::{MemoryRegion, PeripheralKind, PeripheralMap, Status};

    const fn map(name: &'static str, signals: &'static [(&'static str, Pin)]) -> PeripheralMap {
        PeripheralMap {
            name,
            kind: PeripheralKind::Uart,
            hal_instance: "X",
            signals,
        }
    }

    #[test]
    fn whole_catalog_is_valid() {
        assert_eq!(validate_all(), Ok(()));
    }

    #[test]
    fn bare_modules_need_no_leds_or_buttons() {
        let nu40 = Product::find("nu40").unwrap();
        assert!(nu40.leds.is_empty() && nu40.buttons.is_empty());
        assert_eq!(validate(nu40), Ok(()));
        assert!(nu40.is_buildable());
    }

    #[test]
    fn rejects_pin_beyond_port_width() {
        const M: &[PeripheralMap] = &[map("a", &[("S", Pin { port: 1, pin: 16 })])];
        let mut b = NU40_DK;
        b.peripherals = M;
        assert!(matches!(
            validate(&b),
            Err(ValidationError::PinOutOfRange { .. })
        ));
    }

    #[test]
    fn rejects_pin_in_unpopulated_stm32_port_slot() {
        let mut b = NU80_DK;
        b.leds = &[crate::Named {
            name: "x",
            pin: Pin { port: 2, pin: 0 },
            polarity: crate::Polarity::Unverified,
        }];
        assert!(matches!(
            validate(&b),
            Err(ValidationError::PinOutOfRange { .. })
        ));
    }

    #[test]
    fn rejects_two_peripherals_on_one_pin() {
        const M: &[PeripheralMap] = &[
            map("a", &[("S", Pin { port: 0, pin: 1 })]),
            map("b", &[("S", Pin { port: 0, pin: 1 })]),
        ];
        let mut b = NU32;
        b.peripherals = M;
        assert_eq!(
            validate(&b),
            Err(ValidationError::PinConflict {
                first: "a",
                second: "b",
                pin: Pin { port: 0, pin: 1 }
            })
        );
    }

    #[test]
    fn rejects_duplicate_field_names() {
        const M: &[PeripheralMap] = &[map("a", &[]), map("a", &[])];
        let mut b = NU32;
        b.peripherals = M;
        assert_eq!(validate(&b), Err(ValidationError::DuplicateName("a")));
    }

    #[test]
    fn rejects_overlapping_memory() {
        let mut b = NU40_DK;
        b.app_memory = Some(&[
            MemoryRegion {
                name: "FLASH",
                origin: 0,
                length: 100,
            },
            MemoryRegion {
                name: "FLASH",
                origin: 50,
                length: 100,
            },
        ]);
        assert!(matches!(
            validate(&b),
            Err(ValidationError::MemoryOverlap(..))
        ));
    }

    #[test]
    fn rejects_app_memory_larger_than_mcu() {
        let mut b = NU40_DK;
        b.app_memory = Some(&[MemoryRegion {
            name: "FLASH",
            origin: 0,
            length: 2 * 1024 * 1024,
        }]);
        assert_eq!(
            validate(&b),
            Err(ValidationError::MemoryOutsideMcu("FLASH"))
        );
    }

    #[test]
    fn rejects_storage_outside_flash_or_covering_all_of_it() {
        let mut b = NU40_DK;
        b.storage = Some(MemoryRegion {
            name: "STORAGE",
            origin: 0xE0000,
            length: 0x4000,
        });
        assert_eq!(validate(&b), Err(ValidationError::StorageOutsideFlash));
        b.storage = Some(MemoryRegion {
            name: "STORAGE",
            origin: 0x1000,
            length: 0xDF000,
        });
        assert_eq!(validate(&b), Err(ValidationError::StorageOutsideFlash));
    }

    #[test]
    fn rejects_storage_on_a_product_without_mcu() {
        let mut b = NU87;
        b.storage = NU40_DK.storage;
        assert_eq!(validate(&b), Err(ValidationError::StorageWithoutMcu));
    }

    #[test]
    fn every_buildable_product_reserves_storage_inside_flash() {
        for p in PRODUCTS.iter().filter(|p| p.is_buildable()) {
            assert!(p.storage.is_some(), "{}", p.id);
        }
    }

    #[test]
    fn rejects_supported_without_mcu() {
        let mut b = NU87;
        b.support = Support::Supported(Status::Implemented);
        assert_eq!(validate(&b), Err(ValidationError::SupportedWithoutMcu));
    }

    #[test]
    fn rejects_blocked_without_reason() {
        let mut b = NU87;
        b.support = Support::Blocked("");
        assert_eq!(validate(&b), Err(ValidationError::ReasonMissing));
    }

    #[test]
    fn rf_transceiver_cannot_claim_an_mcu() {
        let mut b = NU80;
        b.mcu = Some(&crate::catalog::NRF52840);
        assert_eq!(validate(&b), Err(ValidationError::ClassForbidsMcu));
    }

    #[test]
    fn onboard_components_require_an_mcu() {
        let mut b = NU87;
        b.leds = NU40_DK.leds;
        assert_eq!(validate(&b), Err(ValidationError::OnboardWithoutMcu));
    }

    #[test]
    fn find_ignores_separators_and_case() {
        assert_eq!(Product::find("NU-40_DK").map(|b| b.id), Some("nu40dk"));
        assert!(Product::find("nu99").is_none());
    }

    #[test]
    fn pin_idents_follow_hal_naming() {
        extern crate std;
        use std::string::ToString;
        let nrf = crate::PinIdent(crate::Family::Nrf52, Pin { port: 0, pin: 6 }).to_string();
        let stm = crate::PinIdent(crate::Family::Stm32F4, Pin { port: 2, pin: 13 }).to_string();
        assert_eq!((nrf.as_str(), stm.as_str()), ("P0_06", "PC13"));
    }

    #[test]
    fn every_non_mcu_class_is_not_buildable() {
        for p in PRODUCTS {
            if matches!(
                p.class,
                Class::LinuxSom | Class::RfTransceiver | Class::Accessory
            ) {
                assert!(!p.is_buildable(), "{}", p.id);
            }
        }
    }
}
