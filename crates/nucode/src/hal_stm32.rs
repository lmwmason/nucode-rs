use embassy_stm32::exti::ExtiInput;
use embassy_stm32::gpio::{Level, Output, Pin, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::Peri;
use nucode_core::Polarity;

/// An onboard LED.
pub type Led = nucode_core::Led<Output<'static>>;
/// An onboard push button (async-capable).
pub type Button = nucode_core::Button<ExtiInput<'static, Async>>;

#[allow(dead_code)]
pub(crate) fn led(pin: Peri<'static, impl Pin>, polarity: Polarity) -> Led {
    nucode_core::Led::new(Output::new(pin, Level::Low, Speed::Low), polarity)
}

#[allow(dead_code)]
pub(crate) fn button(_pin: Peri<'static, impl Pin>, _polarity: Polarity) -> Button {
    unreachable!("no STM32 board in the catalog defines a button yet")
}
