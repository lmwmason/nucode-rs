#![no_std]
#![no_main]

use defmt_rtt as _;
use nucode::hal::pwm::{DutyCycle, SimplePwm};
use nucode::prelude::*;
use panic_probe as _;

#[macro_use]
#[path = "spare.rs"]
mod spare;

#[cfg(any(chip_nrf52, chip_nrf53, chip_nrf91))]
macro_rules! pwm_instance {
    ($board:expr) => {
        $board.p.PWM0
    };
}
#[cfg(any(chip_nrf54, chip_stm32))]
macro_rules! pwm_instance {
    ($board:expr) => {
        $board.p.PWM20
    };
}

#[nucode::main]
async fn main(board: Board) {
    let mut pwm = SimplePwm::new_1ch(pwm_instance!(board), spare_pin!(board), &Default::default());
    pwm.set_max_duty(1000);

    loop {
        for duty in (0..=1000u16)
            .step_by(10)
            .chain((0..=1000u16).step_by(10).rev())
        {
            pwm.set_duty(0, DutyCycle::normal(duty));
            delay_ms(5).await;
        }
    }
}
