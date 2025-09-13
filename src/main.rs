#![no_std]
#![no_main]

use cortex_m::asm;
use cortex_m_rt::entry;
use cortex_m_semihosting::hprintln;

#[entry]
fn main() -> ! {
    let _p = stm32h7xx_hal::stm32::Peripherals::take();
    hprintln!("Hello from Arduino GIGA R1 WiFi!");
    hprintln!("STM32H747XI Cortex-M7 is running Rust code");

    let mut counter = 0;
    loop {
        // your code goes here
        hprintln!("Loop iteration: {}", counter);
        counter += 1;

        // Add some delay
        for _ in 0..1_000_000 {
            asm::nop();
        }

        // Print every 10 iterations to avoid flooding
        if counter >= 10 {
            hprintln!("Completed 10 iterations, continuing...");
            counter = 0;
        }
    }
}
