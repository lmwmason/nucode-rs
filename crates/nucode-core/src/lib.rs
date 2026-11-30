//! HAL-independent building blocks for NUCODE boards.
//!
//! [`Led`] and [`Button`] wrap any `embedded-hal` 1.x pin and hide the active level, so
//! board code can say "on" and "pressed" regardless of how the component is wired.
#![no_std]
#![forbid(unsafe_code)]

use core::convert::Infallible;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::digital::Wait;
use embedded_storage::nor_flash::{
    ErrorType, NorFlash, NorFlashError, NorFlashErrorKind, ReadNorFlash,
};

/// Level at which a component is considered active.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Polarity {
    ActiveHigh,
    ActiveLow,
}

/// An LED on an output pin.
pub struct Led<P> {
    pin: P,
    polarity: Polarity,
    lit: bool,
}

impl<P: OutputPin<Error = Infallible>> Led<P> {
    /// Wraps `pin` and switches the LED off.
    pub fn new(mut pin: P, polarity: Polarity) -> Self {
        let _ = match polarity {
            Polarity::ActiveHigh => pin.set_low(),
            Polarity::ActiveLow => pin.set_high(),
        };
        Self {
            pin,
            polarity,
            lit: false,
        }
    }

    pub fn on(&mut self) {
        self.set(true);
    }

    pub fn off(&mut self) {
        self.set(false);
    }

    pub fn set(&mut self, lit: bool) {
        let high = lit == (self.polarity == Polarity::ActiveHigh);
        let _ = if high {
            self.pin.set_high()
        } else {
            self.pin.set_low()
        };
        self.lit = lit;
    }

    pub fn toggle(&mut self) {
        self.set(!self.lit);
    }

    pub fn is_on(&self) -> bool {
        self.lit
    }

    /// Releases the underlying pin.
    pub fn into_inner(self) -> P {
        self.pin
    }
}

/// A push button on an input pin.
pub struct Button<P> {
    pin: P,
    polarity: Polarity,
}

impl<P: InputPin<Error = Infallible>> Button<P> {
    pub fn new(pin: P, polarity: Polarity) -> Self {
        Self { pin, polarity }
    }

    pub fn is_pressed(&mut self) -> bool {
        let high = self.pin.is_high().unwrap_or(false);
        high == (self.polarity == Polarity::ActiveHigh)
    }

    pub fn into_inner(self) -> P {
        self.pin
    }
}

impl<P: InputPin<Error = Infallible> + Wait> Button<P> {
    /// Waits until the button is pressed. Returns immediately if it already is.
    pub async fn wait_for_press(&mut self) {
        let _ = match self.polarity {
            Polarity::ActiveHigh => self.pin.wait_for_high().await,
            Polarity::ActiveLow => self.pin.wait_for_low().await,
        };
    }

    /// Waits until the button is released. Returns immediately if it already is.
    pub async fn wait_for_release(&mut self) {
        let _ = match self.polarity {
            Polarity::ActiveHigh => self.pin.wait_for_low().await,
            Polarity::ActiveLow => self.pin.wait_for_high().await,
        };
    }

    /// Waits for a press that is still held after `settle_ms`, filtering contact bounce.
    pub async fn wait_for_press_debounced(&mut self, delay: &mut impl DelayNs, settle_ms: u32) {
        loop {
            self.wait_for_press().await;
            delay.delay_ms(settle_ms).await;
            if self.is_pressed() {
                return;
            }
        }
    }
}

/// Error from a [`Region`] access.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionError<E> {
    /// The access reaches outside the region.
    OutOfBounds,
    /// The underlying flash reported an error.
    Flash(E),
}

impl<E: NorFlashError> NorFlashError for RegionError<E> {
    fn kind(&self) -> NorFlashErrorKind {
        match self {
            RegionError::OutOfBounds => NorFlashErrorKind::OutOfBounds,
            RegionError::Flash(e) => e.kind(),
        }
    }
}

/// A fixed window of a NOR flash. Offsets are relative to the window and every access is
/// bounds-checked, so storage code cannot touch firmware or bootloader pages.
pub struct Region<F> {
    flash: F,
    start: u32,
    len: u32,
}

impl<F> Region<F> {
    /// `start` is the window's offset in the flash's own address space; `len` is its size in bytes.
    pub const fn new(flash: F, start: u32, len: u32) -> Self {
        Self { flash, start, len }
    }

    pub const fn len(&self) -> u32 {
        self.len
    }

    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn check(&self, offset: u32, size: usize) -> Result<u32, ()> {
        let end = (offset as u64) + size as u64;
        if end <= self.len as u64 {
            Ok(self.start + offset)
        } else {
            Err(())
        }
    }
}

impl<F: ErrorType> ErrorType for Region<F> {
    type Error = RegionError<F::Error>;
}

impl<F: ReadNorFlash> ReadNorFlash for Region<F> {
    const READ_SIZE: usize = F::READ_SIZE;

    fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Self::Error> {
        let at = self
            .check(offset, bytes.len())
            .map_err(|()| RegionError::OutOfBounds)?;
        self.flash.read(at, bytes).map_err(RegionError::Flash)
    }

    fn capacity(&self) -> usize {
        self.len as usize
    }
}

impl<F: NorFlash> NorFlash for Region<F> {
    const WRITE_SIZE: usize = F::WRITE_SIZE;
    const ERASE_SIZE: usize = F::ERASE_SIZE;

    fn erase(&mut self, from: u32, to: u32) -> Result<(), Self::Error> {
        if to < from {
            return Err(RegionError::OutOfBounds);
        }
        let at = self
            .check(from, (to - from) as usize)
            .map_err(|()| RegionError::OutOfBounds)?;
        self.flash
            .erase(at, at + (to - from))
            .map_err(RegionError::Flash)
    }

    fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Self::Error> {
        let at = self
            .check(offset, bytes.len())
            .map_err(|()| RegionError::OutOfBounds)?;
        self.flash.write(at, bytes).map_err(RegionError::Flash)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::future::Future;
    use core::pin::pin;
    use core::task::{Context, Poll, Waker};
    use embedded_hal::digital::ErrorType as PinErrorType;

    #[derive(Default)]
    struct MockPin {
        high: bool,
        writes: u32,
        waits: u32,
    }

    impl PinErrorType for MockPin {
        type Error = Infallible;
    }

    impl OutputPin for MockPin {
        fn set_low(&mut self) -> Result<(), Infallible> {
            self.high = false;
            self.writes += 1;
            Ok(())
        }
        fn set_high(&mut self) -> Result<(), Infallible> {
            self.high = true;
            self.writes += 1;
            Ok(())
        }
    }

    impl InputPin for MockPin {
        fn is_high(&mut self) -> Result<bool, Infallible> {
            Ok(self.high)
        }
        fn is_low(&mut self) -> Result<bool, Infallible> {
            Ok(!self.high)
        }
    }

    impl Wait for MockPin {
        async fn wait_for_high(&mut self) -> Result<(), Infallible> {
            self.waits += 1;
            self.high = true;
            Ok(())
        }
        async fn wait_for_low(&mut self) -> Result<(), Infallible> {
            self.waits += 1;
            self.high = false;
            Ok(())
        }
        async fn wait_for_rising_edge(&mut self) -> Result<(), Infallible> {
            Ok(())
        }
        async fn wait_for_falling_edge(&mut self) -> Result<(), Infallible> {
            Ok(())
        }
        async fn wait_for_any_edge(&mut self) -> Result<(), Infallible> {
            Ok(())
        }
    }

    struct NoDelay {
        calls: u32,
    }

    impl DelayNs for NoDelay {
        async fn delay_ns(&mut self, _: u32) {
            self.calls += 1;
        }
    }

    fn block_on<F: Future>(f: F) -> F::Output {
        let mut f = pin!(f);
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(v) = f.as_mut().poll(&mut cx) {
                return v;
            }
        }
    }

    struct RamFlash {
        mem: [u8; 64],
    }

    #[derive(Debug, PartialEq, Eq)]
    struct Never;

    impl NorFlashError for Never {
        fn kind(&self) -> NorFlashErrorKind {
            NorFlashErrorKind::Other
        }
    }

    impl embedded_storage::nor_flash::ErrorType for RamFlash {
        type Error = Never;
    }

    impl ReadNorFlash for RamFlash {
        const READ_SIZE: usize = 1;
        fn read(&mut self, offset: u32, bytes: &mut [u8]) -> Result<(), Never> {
            bytes.copy_from_slice(&self.mem[offset as usize..offset as usize + bytes.len()]);
            Ok(())
        }
        fn capacity(&self) -> usize {
            self.mem.len()
        }
    }

    impl NorFlash for RamFlash {
        const WRITE_SIZE: usize = 4;
        const ERASE_SIZE: usize = 16;
        fn erase(&mut self, from: u32, to: u32) -> Result<(), Never> {
            self.mem[from as usize..to as usize].fill(0xFF);
            Ok(())
        }
        fn write(&mut self, offset: u32, bytes: &[u8]) -> Result<(), Never> {
            self.mem[offset as usize..offset as usize + bytes.len()].copy_from_slice(bytes);
            Ok(())
        }
    }

    fn region() -> Region<RamFlash> {
        Region::new(RamFlash { mem: [0xAB; 64] }, 32, 16)
    }

    #[test]
    fn region_offsets_are_relative_to_the_window() {
        let mut r = region();
        r.erase(0, 16).unwrap();
        r.write(4, &[1, 2, 3, 4]).unwrap();
        let mut buf = [0; 4];
        r.read(4, &mut buf).unwrap();
        assert_eq!(buf, [1, 2, 3, 4]);
        assert_eq!(r.capacity(), 16);
        assert_eq!(&r.flash.mem[36..40], &[1, 2, 3, 4]);
    }

    #[test]
    fn region_never_touches_bytes_outside_the_window() {
        let mut r = region();
        r.erase(0, 16).unwrap();
        assert!(r.flash.mem[..32].iter().all(|b| *b == 0xAB));
        assert!(r.flash.mem[32..48].iter().all(|b| *b == 0xFF));
        assert!(r.flash.mem[48..].iter().all(|b| *b == 0xAB));
    }

    #[test]
    fn region_rejects_out_of_bounds_access_without_calling_the_flash() {
        let mut r = region();
        let mut buf = [0; 4];
        assert_eq!(r.read(14, &mut buf), Err(RegionError::OutOfBounds));
        assert_eq!(r.write(16, &[0; 4]), Err(RegionError::OutOfBounds));
        assert_eq!(r.erase(0, 17), Err(RegionError::OutOfBounds));
        assert_eq!(r.erase(8, 4), Err(RegionError::OutOfBounds));
        assert_eq!(r.flash.mem, [0xAB; 64]);
        assert_eq!(
            RegionError::<Never>::OutOfBounds.kind(),
            NorFlashErrorKind::OutOfBounds
        );
    }

    #[test]
    fn region_handles_offset_overflow() {
        let mut r = region();
        assert_eq!(r.read(u32::MAX, &mut [0; 2]), Err(RegionError::OutOfBounds));
    }

    #[test]
    fn active_high_led_drives_pin_high_when_on() {
        let mut led = Led::new(MockPin::default(), Polarity::ActiveHigh);
        assert!(!led.is_on());
        led.on();
        assert!(led.is_on() && led.into_inner().high);
    }

    #[test]
    fn active_low_led_starts_off_with_pin_high() {
        let led = Led::new(MockPin::default(), Polarity::ActiveLow);
        assert!(!led.is_on() && led.into_inner().high);
    }

    #[test]
    fn active_low_led_drives_pin_low_when_on() {
        let mut led = Led::new(MockPin::default(), Polarity::ActiveLow);
        led.on();
        assert!(led.is_on());
        assert!(!led.into_inner().high);
    }

    #[test]
    fn toggle_alternates_and_writes_every_time() {
        let mut led = Led::new(MockPin::default(), Polarity::ActiveHigh);
        led.toggle();
        led.toggle();
        led.toggle();
        assert!(led.is_on());
        assert_eq!(led.into_inner().writes, 4);
    }

    #[test]
    fn button_reads_polarity() {
        let low = MockPin {
            high: false,
            ..Default::default()
        };
        assert!(Button::new(low, Polarity::ActiveLow).is_pressed());
        let high = MockPin {
            high: true,
            ..Default::default()
        };
        assert!(!Button::new(high, Polarity::ActiveLow).is_pressed());
        let high = MockPin {
            high: true,
            ..Default::default()
        };
        assert!(Button::new(high, Polarity::ActiveHigh).is_pressed());
    }

    #[test]
    fn active_low_press_waits_for_low() {
        let mut b = Button::new(
            MockPin {
                high: true,
                ..Default::default()
            },
            Polarity::ActiveLow,
        );
        block_on(b.wait_for_press());
        assert!(b.is_pressed());
        block_on(b.wait_for_release());
        assert!(!b.is_pressed());
    }

    #[test]
    fn debounce_accepts_a_held_press_after_one_settle_delay() {
        let mut b = Button::new(
            MockPin {
                high: true,
                ..Default::default()
            },
            Polarity::ActiveLow,
        );
        let mut d = NoDelay { calls: 0 };
        block_on(b.wait_for_press_debounced(&mut d, 20));
        assert_eq!(d.calls, 1);
        assert_eq!(b.into_inner().waits, 1);
    }
}
