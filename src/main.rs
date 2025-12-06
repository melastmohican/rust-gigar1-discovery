#![no_std]
#![no_main]

use defmt_rtt as _;
use panic_probe as _;

use cortex_m::asm;
use cortex_m_rt::entry;
use defmt::{info, println};

#[entry]
fn main() -> ! {
    let _p = stm32h7xx_hal::stm32::Peripherals::take();
    info!("Hello from Arduino GIGA R1 WiFi!");
    println!("STM32H747XI Cortex-M7 is running Rust code");

    let mut counter = 0;
    loop {
        // your code goes here
        info!("Loop iteration: {}", counter);
        counter += 1;

        // Add some delay
        for _ in 0..1_000_000 {
            asm::nop();
        }

        // Print every 10 iterations to avoid flooding
        if counter >= 10 {
            info!("Completed 10 iterations, continuing...");
            counter = 0;
        }
    }
}
