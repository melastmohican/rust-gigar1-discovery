# rust-gigar1-discovery
Embedded Rust with Arduino GIGA R1 WiFi

## Restoring Arduino Bootloader

When developing bare-metal Rust applications, flashing your program to the Arduino GIGA R1 WiFi will overwrite the existing Arduino bootloader. If you need to revert to the original Arduino firmware or resolve debugging issues, you'll need to re-flash the bootloader.

### Steps to Restore the Bootloader:

1.  **Enter DFU Mode:**
    *   Connect your GIGA R1 WiFi board to your computer via USB-C.
    *   Locate the **BOOT0** and **RST** (Reset) buttons on the board.
    *   Press and **hold down** the **BOOT0** button.
    *   While still holding BOOT0, press and release the **RST** button once.
    *   Release the **BOOT0** button.
    *   The board is now in DFU mode, and will likely not appear as a standard serial port.

2.  **Flash the Bootloader:**
    *   Follow the official Arduino guide for detailed instructions on how to use `dfu-util` (recommended) or STM32CubeProgrammer to flash the bootloader file (`GIGA_bootloader.bin`) onto your board.

    [Official Arduino Guide: Burn the bootloader on GIGA R1 WiFi](https://support.arduino.cc/hc/en-us/articles/7991505977116-Burn-the-bootloader-on-GIGA-R1-WiFi)

After flashing, disconnect and reconnect your GIGA R1 WiFi. It should now be recognized by the Arduino IDE again.
