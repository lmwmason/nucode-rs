use embassy_nrf::gpio::{AnyPin, Input, Level, Output, OutputDrive, Pin, Pull};
use embassy_nrf::{interrupt::typelevel::Binding, spim, twim, uarte, Peri};
use nucode_core::Polarity;

/// An onboard LED.
pub type Led = nucode_core::Led<Output<'static>>;
/// An onboard push button (async-capable).
pub type Button = nucode_core::Button<Input<'static>>;

#[allow(dead_code)]
pub(crate) fn led(pin: Peri<'static, impl Pin>, polarity: Polarity) -> Led {
    nucode_core::Led::new(
        Output::new(pin, Level::Low, OutputDrive::Standard),
        polarity,
    )
}

#[allow(dead_code)]
pub(crate) fn button(pin: Peri<'static, impl Pin>, polarity: Polarity) -> Button {
    let pull = match polarity {
        Polarity::ActiveLow => Pull::Up,
        Polarity::ActiveHigh => Pull::Down,
    };
    nucode_core::Button::new(Input::new(pin, pull), polarity)
}

type AnyP = Peri<'static, AnyPin>;

/// A UART instance with its board pins; call [`Uart::open`] to get a driver.
pub struct Uart<T: uarte::Instance> {
    pub instance: Peri<'static, T>,
    pub tx: AnyP,
    pub rx: AnyP,
    pub rts: Option<AnyP>,
    pub cts: Option<AnyP>,
}

impl<T: uarte::Instance> Uart<T> {
    #[allow(dead_code)]
    pub(crate) fn new(
        instance: Peri<'static, T>,
        tx: AnyP,
        rx: AnyP,
        rts: Option<AnyP>,
        cts: Option<AnyP>,
    ) -> Self {
        Self {
            instance,
            tx,
            rx,
            rts,
            cts,
        }
    }

    /// Opens the UART without flow control using your own `bind_interrupts!` binding
    /// (build without the `irqs` feature). Most programs use `open` instead.
    pub fn open_with(
        self,
        irq: impl Binding<T::Interrupt, uarte::InterruptHandler<T>> + 'static,
        config: uarte::Config,
    ) -> uarte::Uarte<'static> {
        uarte::Uarte::new(self.instance, self.rx, self.tx, irq, config)
    }

    /// Opens the UART with RTS/CTS flow control, or gives the bundle back if the board
    /// does not wire both lines.
    pub fn open_with_flow_control_with(
        self,
        irq: impl Binding<T::Interrupt, uarte::InterruptHandler<T>> + 'static,
        config: uarte::Config,
    ) -> Result<uarte::Uarte<'static>, Self> {
        match (self.rts, self.cts) {
            (Some(rts), Some(cts)) => Ok(uarte::Uarte::new_with_rtscts(
                self.instance,
                self.rx,
                self.tx,
                cts,
                rts,
                irq,
                config,
            )),
            (rts, cts) => Err(Self { rts, cts, ..self }),
        }
    }
}

/// An I2C (TWIM) instance with its board pins.
pub struct I2c<T: twim::Instance> {
    pub instance: Peri<'static, T>,
    pub sda: AnyP,
    pub scl: AnyP,
}

impl<T: twim::Instance> I2c<T> {
    #[allow(dead_code)]
    pub(crate) fn new(instance: Peri<'static, T>, sda: AnyP, scl: AnyP) -> Self {
        Self { instance, sda, scl }
    }

    /// Opens the bus. `tx_ram_buffer` stages writes from flash (use `&mut []` if every
    /// write comes from RAM); the HAL requires it to be a `'static` buffer.
    pub fn open_with(
        self,
        irq: impl Binding<T::Interrupt, twim::InterruptHandler<T>> + 'static,
        config: twim::Config,
        tx_ram_buffer: &'static mut [u8],
    ) -> twim::Twim<'static> {
        twim::Twim::new(
            self.instance,
            irq,
            self.sda,
            self.scl,
            config,
            tx_ram_buffer,
        )
    }
}

/// An SPI (SPIM) instance with its board pins.
pub struct Spi<T: spim::Instance> {
    pub instance: Peri<'static, T>,
    pub sck: AnyP,
    pub mosi: AnyP,
    pub miso: AnyP,
    /// Chip-select pin when the board wires one; drive it as a GPIO output.
    pub cs: Option<AnyP>,
}

impl<T: spim::Instance> Spi<T> {
    #[allow(dead_code)]
    pub(crate) fn new(
        instance: Peri<'static, T>,
        sck: AnyP,
        mosi: AnyP,
        miso: AnyP,
        cs: Option<AnyP>,
    ) -> Self {
        Self {
            instance,
            sck,
            mosi,
            miso,
            cs,
        }
    }

    pub fn open_with(
        self,
        irq: impl Binding<T::Interrupt, spim::InterruptHandler<T>> + 'static,
        config: spim::Config,
    ) -> (spim::Spim<'static>, Option<AnyP>) {
        (
            spim::Spim::new(self.instance, irq, self.sck, self.miso, self.mosi, config),
            self.cs,
        )
    }
}
