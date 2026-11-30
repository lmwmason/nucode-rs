//! HAL-independent building blocks for NUCODE boards.
//!
//! [`Led`] and [`Button`] wrap any `embedded-hal` 1.x pin and hide the active level, so
//! board code can say "on" and "pressed" regardless of how the component is wired.
#![no_std]

use core::convert::Infallible;
use embedded_hal::digital::{InputPin, OutputPin};
use embedded_hal_async::delay::DelayNs;
use embedded_hal_async::digital::Wait;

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

#[cfg(test)]
mod tests {
    use super::*;
    use core::future::Future;
    use core::pin::pin;
    use core::task::{Context, Poll, Waker};
    use embedded_hal::digital::ErrorType;

    #[derive(Default)]
    struct MockPin {
        high: bool,
        writes: u32,
        waits: u32,
    }

    impl ErrorType for MockPin {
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
