#![no_std]
#![no_main]

use panic_halt as _;
use stm32n6::stm32n657::Peripherals;

#[cortex_m_rt::entry]
fn main() -> ! {
    // No interrupts or other cores touch the peripherals before this point,
    // so stealing the peripheral singletons at startup is safe here.
    let dp = unsafe { Peripherals::steal() };

    // Enable the GPIOG peripheral clock (AHB4 enable-set register).
    dp.RCC.ahb4ensr().write(|w| w.gpiogens().set_bit());

    // PG0 = green user LED (LD6) on the NUCLEO-N657X0-Q, as output.
    dp.GPIOG
        .moder()
        .modify(|_, w| unsafe { w.mode0().bits(0b01) });

    loop {
        // The user LEDs are active-low: high = off, low = on.
        dp.GPIOG.bsrr().write(|w| w.bs0().set_bit());
        delay();
        dp.GPIOG.bsrr().write(|w| w.br0().set_bit());
        delay();
    }
}

fn delay() {
    for _ in 0..8_000_000 {
        cortex_m::asm::nop();
    }
}
