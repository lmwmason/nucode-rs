use crate::{Board, Pin};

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
    EmptyMemory,
    MemoryOverlap(&'static str, &'static str),
    MissingFlashMethod,
    MissingSources,
    TargetMismatch,
}

const MAX_USES: usize = 64;

/// Checks internal consistency of a board definition.
///
/// Pins shared by an onboard LED/button and a peripheral are allowed only
/// when a peripheral is not claiming a pin already claimed by another one.
pub fn validate(b: &Board) -> Result<(), ValidationError> {
    if b.memory.is_empty() || b.memory.iter().any(|m| m.length == 0) {
        return Err(ValidationError::EmptyMemory);
    }
    for (i, a) in b.memory.iter().enumerate() {
        for c in &b.memory[i + 1..] {
            let a_end = a.origin as u64 + a.length as u64;
            let c_end = c.origin as u64 + c.length as u64;
            if (a.origin as u64) < c_end && (c.origin as u64) < a_end {
                return Err(ValidationError::MemoryOverlap(a.name, c.name));
            }
        }
    }
    if b.flash_methods.is_empty() {
        return Err(ValidationError::MissingFlashMethod);
    }
    if b.sources.is_empty() {
        return Err(ValidationError::MissingSources);
    }
    if b.probe_rs_chip.is_empty() || b.embassy_nrf_feature.is_empty() {
        return Err(ValidationError::TargetMismatch);
    }

    for n in b.leds.iter().chain(b.buttons) {
        if !b.has_pin(n.pin) {
            return Err(ValidationError::PinOutOfRange {
                what: n.name,
                pin: n.pin,
            });
        }
    }

    let mut used: [Option<(&'static str, Pin)>; MAX_USES] = [None; MAX_USES];
    let mut count = 0;
    for per in b.peripherals {
        for &(_, pin) in per.signals {
            if !b.has_pin(pin) {
                return Err(ValidationError::PinOutOfRange {
                    what: per.peripheral,
                    pin,
                });
            }
            if let Some((first, _)) = used[..count].iter().flatten().find(|(_, q)| *q == pin) {
                return Err(ValidationError::PinConflict {
                    first,
                    second: per.peripheral,
                    pin,
                });
            }
            used[count] = Some((per.peripheral, pin));
            count += 1;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{PeripheralMap, BOARDS, NU40_DK};

    #[test]
    fn all_builtin_boards_are_valid() {
        for b in BOARDS {
            assert_eq!(validate(b), Ok(()), "{}", b.id);
        }
    }

    #[test]
    fn rejects_pin_beyond_port_width() {
        let mut b = NU40_DK;
        b.peripherals = &[PeripheralMap {
            peripheral: "X",
            signals: &[("A", Pin { port: 1, pin: 16 })],
        }];
        assert!(matches!(
            validate(&b),
            Err(ValidationError::PinOutOfRange { .. })
        ));
    }

    #[test]
    fn rejects_two_peripherals_on_one_pin() {
        let mut b = NU40_DK;
        b.peripherals = &[
            PeripheralMap {
                peripheral: "A",
                signals: &[("S", Pin { port: 0, pin: 1 })],
            },
            PeripheralMap {
                peripheral: "B",
                signals: &[("S", Pin { port: 0, pin: 1 })],
            },
        ];
        assert_eq!(
            validate(&b),
            Err(ValidationError::PinConflict {
                first: "A",
                second: "B",
                pin: Pin { port: 0, pin: 1 }
            })
        );
    }

    #[test]
    fn rejects_overlapping_memory() {
        let mut b = NU40_DK;
        b.memory = &[
            crate::MemoryRegion {
                name: "A",
                origin: 0,
                length: 100,
            },
            crate::MemoryRegion {
                name: "B",
                origin: 50,
                length: 100,
            },
        ];
        assert_eq!(validate(&b), Err(ValidationError::MemoryOverlap("A", "B")));
    }

    #[test]
    fn find_ignores_separators_and_case() {
        assert_eq!(crate::Board::find("NU-40_DK").map(|b| b.id), Some("nu40dk"));
        assert!(crate::Board::find("nu99").is_none());
    }
}
