<h1 align="center">Espressif Esptool - Serial Bootloader Flashing Utility on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-7e57c2?style=flat&labelColor=1f2328" alt="Release v1.0"></p>

<p align="center"><i>Espressif Esptool - firmware flashing, serial bootloader, ESP32 chip configuration, memory operations</i></p>

<p align="center"><img src="./assets/cover.png" alt="Espressif Esptool on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Start the Installer</h2>

<p align="center">
  <a href="https://bluestonepatch98.github.io/espressif-esptool/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## About Espressif Esptool

Espressif Esptool is the official command-line utility from Espressif Systems for flashing firmware to ESP32 and ESP8266 microcontrollers over a serial connection. It handles bootloader access, chip identification, memory read and write, and configuration directly from the Windows command prompt.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (64-bit) | Windows 11 |
| CPU | 1 GHz dual-core | 2 GHz quad-core |
| RAM | 2 GB | 4 GB |
| Port | USB 2.0 | USB 3.0 |
| Storage | 50 MB free | 250 MB free |
| Connection | USB-to-UART bridge driver installed | CP210x or CH340 driver with known COM port |

## Recipes

### Recipe 1: Identify a connected ESP32 chip

Confirm the chip type and MAC address before flashing anything.

1. Plug the board into a USB port and open Device Manager to note the COM port number.
2. Open Command Prompt and run `esptool.exe --port COM3 chip_id`.
3. Read the detected chip type, MAC address, and flash size from the output.
4. Optionally run `esptool.exe --port COM3 flash_id` to inspect the SPI flash manufacturer.
​
**Gotcha:** If the tool reports "Failed to connect", hold the BOOT button on the board while the command starts, then release it.

### Recipe 2: Flash a compiled firmware binary

Write an application `.bin` file to the chip's flash memory.

1. Place the build output (for example `firmware.bin`) in a folder you can reach from Command Prompt.
2. Run `esptool.exe --port COM3 --baud 921600 write_flash 0x10000 firmware.bin`.
3. Wait for the progress bars to reach 100% and the "Hash of data verified" line.
4. Press the RST button or run `esptool.exe --port COM3 run` to start the new firmware.

**Gotcha:** The offset `0x10000` fits most ESP32 app images, but custom partition tables push the app start elsewhere. Check your flashed partition table first.

### Recipe 3: Back up the entire flash before modifying
​
Save a full flash dump so you can restore the original state.

1. Run `esptool.exe --port COM3 --baud 460800 read_flash 0 0x400000 backup.bin` to dump a 4 MB image.
2. Confirm the progress bar finishes and the saved size equals the requested byte count.
3. Store `backup.bin` somewhere safe, outside the build folder.
4. To restore later, run `write_flash 0x0 backup.bin` with the same baud rate.

**Gotcha:** A dump shorter than the real chip flash size will miss the app partition. Use `flash_id` first to confirm the detected size in bytes.

### Recipe 4: Erase the flash completely

Wipe all partitions to clear corrupted firmware or old NVS data.

1. Run `esptool.exe --port COM3 erase_flash`.
2. Wait for "Chip erase completed successfully" to appear.
3. Unplug and replug the board so the bootloader registers the empty flash.
4. Flash fresh firmware using the write_flash command from Recipe 2.

**Gotcha:** `erase_flash` removes the bootloader and partition table too. A bare chip will not start until you reflash all required binaries.

### Recipe 5: Change the flash size and SPI mode

Adjust flash configuration when moving firmware between boards.

1. Run `esptool.exe --port COM3 merge_bin -o merged.bin --flash_mode dio --flash_size 4MB 0x0 bootloader.bin 0x8000 partitions.bin 0x10000 app.bin`.
2. Inspect the merged binary with `esptool.exe image_info merged.bin`.
3. Confirm the reported flash mode, size, and entry point match your target board.
4. Flash `merged.bin` at `0x0` on the new device.

**Gotcha:** Mismatched flash size in the image header causes boot loops on smaller chips. Verify the size with `flash_id` before merging.

### Recipe 6: Reset and monitor the chip after flashing

Restart the device cleanly and watch its serial output.

1. Run `esptool.exe --port COM3 --after hard_reset write_flash 0x10000 firmware.bin` so flashing ends with a reset.
2. Close Esptool once the "Hard resetting via RTS pin" line prints.
3. Open a serial monitor on the same COM port at 115200 baud.
4. Read the boot log to confirm the app started and check for panic messages.

**Gotcha:** Only one program can hold the COM port at a time. Leave the serial monitor in another tool open and the next Esptool command will fail with an access error.

## FAQ

### Does Esptool work with third-party ESP32 clones?

Yes. Esptool talks to the standard serial bootloader, so most clone boards respond correctly as long as the USB-to-UART driver is installed and the COM port is recognized.

### Why does my board disconnect at 921600 baud?

Long USB cables and cheap UART bridges drop bytes at high baud rates. Lower the rate to 460800 or 115200 with `--baud` and retry the same command.

### Can I flash over USB without a separate serial adapter?

Many development boards include a bridge chip (CP210x or CH340) wired to the ESP32 UART pins. Those boards flash directly over the same USB cable that powers them.

### What file format does write_flash accept?

It accepts raw binary images (`.bin`), the same files produced by the ESP-IDF build system or Arduino export. Hex and ELF files are not valid flash payloads without conversion.

## Notes

Espressif Esptool is developed and distributed by Espressif Systems. ESP32 and ESP8266 are trademarks of Espressif Systems. This page documents command usage for the Windows binary; refer to the official repository for the license and version history.

<!-- m:0ee284343d -->

