# Boards with ESP chips

As of 2026-12-29. Data file: `iot-boards-esp.json` (58 boards, 124 headers, 1415 pins). No board was in our hands: nothing here is tested on hardware.

## Recommendation

1. **Draw first the 24 boards listed below.** They cover the ESP chip families up to ESP32-P4, the boards people really have on the desk, and the ones that fit in a cabinet. **Not covered: ESP32-S31**, in mass production since 27 July 2026 ([news](https://www.espressif.com/en/news/ESP32_S31_Mass_Production), documented), and ESP32-H4 and ESP32-H21, which already have official boards ([board list](https://www.espressif.com/en/products/devkits), documented). See "Missing chips". The other 34 entries can follow with the same template.
2. **For new cabinet devices prefer ESP32-S3 with wired Ethernet** (Waveshare ESP32-S3-ETH-8DI-8RO; M5Stack StamPLC where Wi-Fi is enough) or an ESP32 with Ethernet (Olimex ESP32-POE-ISO). Both chips have Secure Boot V2 with RSA-3072, the ESP32 only from chip revision 3.0. The flash size of the Waveshare board is not stated by the vendor: check it for two firmware images before a choice.
3. **Treat ESP8266 as read and maintain only.** It has no Bluetooth and no secure boot, and OTA on it is only as safe as the firmware makes it. ESP-01 with 1 MB is tight for OTA, because the running and the new program must both fit (our estimate; the Arduino documentation only rules out 512 KB).
4. **Do not promise secure boot for ESP32-C61** yet: its only scheme (ECDSA-256) is marked "not recommended for production" by the vendor.
5. **Wire only by a drawing whose pin order is `documented`.** For NodeMCU V3, ESP32 DEVKIT V1 (30 pins) and ESP32-CAM the order comes from third parties or shop copies; clones differ. Show that next to the drawing.

### First 24 boards

| Group | Boards (`id` in the JSON) |
|---|---|
| ESP8266 | `lolin-d1-mini-v4`, `nodemcu-devkit-v2`, `nodemcu-v3-lolin`, `ai-thinker-esp-01s` |
| ESP32 | `espressif-esp32-devkitc-v4`, `doit-esp32-devkit-v1-30`, `ai-thinker-esp32-cam`, `wireless-tag-wt32-eth01`, `olimex-esp32-poe` |
| Newer chips, official | `espressif-esp32-s2-devkitc-1`, `espressif-esp32-s3-devkitc-1`, `espressif-esp8684-devkitm-1` (C2), `espressif-esp32-c3-devkitm-1`, `espressif-esp32-c5-devkitc-1`, `espressif-esp32-c6-devkitc-1`, `espressif-esp32-c61-devkitc-1`, `espressif-esp32-h2-devkitm-1`, `espressif-esp32-p4-function-ev-board` (end of life; draw it as ESP32-P4X-Function-EV-Board, same 40-pin order) |
| Small, common | `seeed-xiao-esp32s3`, `arduino-nano-esp32` |
| Cabinet | `m5stack-stamplc`, `waveshare-esp32-s3-eth-8di-8ro`, `kincony-kc868-a16`, `norvi-iiot-ae01-r` |

`nodemcu-devkit-v2` and `norvi-iiot-ae01-r` have a pin order but no measured positions; `industrial-shields-esp32-plc-family` has no pin table at all and must not be drawn with pins yet.

## What differs between the chips

"Free pins" counts the GPIOs on the headers of the named board without flash, PSRAM and strapping pins. It is counted from the JSON and still contains UART0, USB and LED pins.

| Chip | Radio | Ethernet MAC | USB in the chip | Strapping pins | Free pins (board) | Secure Boot V2 |
|---|---|---|---|---|---|---|
| ESP8266 | Wi-Fi 4 | no | none, needs USB-UART | 0, 2, 15 | 8 (D1 mini) | none in the datasheet |
| ESP32 | Wi-Fi 4, BT 4.2 classic + LE | **yes** | none, needs USB-UART | 0, 2, 5, 12, 15 | 21, of these 4 input only (DevKitC V4) | RSA-3072, **1 key**, only from chip revision 3.0 |
| ESP32-S2 | Wi-Fi 4 | no | USB OTG | 0, 45, 46 | 33 (DevKitC-1) | RSA-3072, 3 keys |
| ESP32-S3 | Wi-Fi 4, BLE 5 | no | USB OTG and Serial/JTAG | 0, 3, 45, 46 | 29 (DevKitC-1 N16R8) | RSA-3072, 3 keys |
| ESP32-C2 | Wi-Fi 4, BLE 5 | no | none, needs USB-UART | 8, 9 | 12 (ESP8684-DevKitM-1) | ECDSA-256, 1 key block shared with flash encryption |
| ESP32-C3 | Wi-Fi 4, BLE 5 | no | Serial/JTAG | 2, 8, 9 | 12 (DevKitM-1) | RSA-3072, 3 keys, from chip revision 0.3 |
| ESP32-C5 | Wi-Fi 6 at 2.4 **and 5 GHz**, BLE, 802.15.4 | no | Serial/JTAG | 2, 3, 7, 25-28 | 14 (DevKitC-1) | RSA-3072, 3 keys; ECDSA not recommended |
| ESP32-C6 | Wi-Fi 6 at 2.4 GHz, BLE, 802.15.4 | no | Serial/JTAG | 4, 5, 8, 9, 15 | 18 (DevKitC-1) | RSA-3072 or ECDSA-256, 3 keys |
| ESP32-C61 | Wi-Fi 6 at 2.4 GHz, BLE | no | Serial/JTAG | 3, 4, 7, 8, 9 | 17 (DevKitC-1) | ECDSA-256 only, **not recommended for production** |
| ESP32-H2 | BLE, 802.15.4, **no Wi-Fi** | no | Serial/JTAG | 8, 9, 25 | 16 (DevKitM-1) | RSA-3072; ECDSA not recommended |
| ESP32-P4 | none (ESP32-C6 on the board) | **yes** | OTG high speed, OTG full speed, Serial/JTAG | 34-38 | 20 (Function-EV-Board) | RSA-3072, 3 keys; ECDSA not recommended |

Sources, all documented: [ESP8266EX](https://documentation.espressif.com/0a-esp8266ex_datasheet_en.pdf), [ESP32](https://documentation.espressif.com/esp32_datasheet_en.pdf), [S2](https://documentation.espressif.com/esp32-s2_datasheet_en.pdf), [S3](https://documentation.espressif.com/esp32-s3_datasheet_en.pdf), [C2](https://documentation.espressif.com/esp8684_datasheet_en.pdf), [C3](https://documentation.espressif.com/esp32-c3_datasheet_en.pdf), [C5](https://documentation.espressif.com/esp32-c5_datasheet_en.pdf), [C6](https://documentation.espressif.com/esp32-c6_datasheet_en.pdf), [C61](https://documentation.espressif.com/esp32-c61_datasheet_en.pdf), [H2](https://documentation.espressif.com/esp32-h2_datasheet_en.pdf), [P4, pre-release v0.7](https://documentation.espressif.com/esp32-p4_datasheet_en.pdf); secure boot from `https://docs.espressif.com/projects/esp-idf/en/stable/<chip>/security/secure-boot-v2.html` (ESP-IDF v6.1.1).

## What this means for OTCenter

- **First load is local.** OTA needs firmware on the device that supports it, two app partitions and an `otadata` partition ([ESP-IDF OTA](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/ota.html), documented). A factory-new board has to be flashed once over USB or UART.
- **Rollback exists but is off until configured.** With `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE` a new image that does not confirm itself is dropped at the next reset (same source, documented). Our firmware template should require it.
- **Secure boot cannot be undone.** Enabling it burns eFuses; after that every image must carry a matching signature, and revoking all keys makes the device unusable (documented, secure boot pages). OTCenter must never switch it on by itself, and it has to store which key a device expects.
- **Signed OTA is possible without secure boot** (`CONFIG_SECURE_SIGNED_APPS_NO_SECURE_BOOT`, documented). This is the sensible default: it protects the network path, not against somebody at the board. Limits ([ESP32 page](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/security/secure-boot-v2.html), documented): on ESP32 the RSA scheme needs chip revision 3.0 or later; the first image must already be signed, otherwise the device accepts no update; the image is not checked at boot; only the first signature counts, so a change of key needs a plan.
- **ESP8266 OTA** (Arduino core) needs room for the running and the new program; no protection is on by default, signed updates exist ([source](https://arduino-esp8266.readthedocs.io/en/latest/ota_updates/readme.html), documented).
- **Pins on cabinet boards are often not GPIOs.** StamPLC (AW9523B), Waveshare 8DI-8RO (TCA9554) and KC868 (PCF8574) drive relays through I2C expanders. A pin monitor has to read the expander; the maps are in `internal_pins`.
- **Relays on strapping pins can move at reset:** NORVI AE01-R (GPIO2, 12, 15), LILYGO T-Relay (GPIO5, 12), Waveshare Relay-6CH (GPIO45, 46). Warn before a remote restart or update. That they move is an inference from the pin maps, not a measurement.
- **USB is not the same everywhere.** Boards with a USB-UART bridge show a CP210x or CH340 class port; native USB shows the chip itself and can disappear when the firmware uses those pins. Two connectors on a board mean one of each.
- **Olimex ESP32-POE is not isolated:** the vendor warns against USB **or an external supply** together with PoE. Use ESP32-POE-ISO ([vendor page](https://www.olimex.com/Products/IoT/ESP32/ESP32-POE/open-source-hardware), [pinout](https://github.com/OLIMEX/ESP32-POE/blob/master/DOCUMENTS/ESP32-POE-PINOUT.png), documented). The WROVER variants use other pins: Ethernet clock on GPIO0 instead of GPIO17, GPIO33 instead of GPIO16. Firmware for one variant does not fit the other.

## Service life

| Fact | Status |
|---|---|
| Espressif promises supply of ESP8266 until 2029-01-01 at least, ESP32 15 years from 2016, S2 12 years from 2020 ([longevity page](https://www.espressif.com/en/products/longevity-commitment)) | documented |
| End of life: ESP32-S3-DevKitM-1, ESP32-C3-DevKitC-02 (user guides), ESP32-P4-Function-EV-Board ([P4 board list](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32p4/index.html) and the menu of its user guide) | documented |
| ESP32-P4 chip revision 3.x differs from earlier ones and has its own board, [ESP32-P4X-Function-EV-Board](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32p4/esp32-p4x-function-ev-board/user_guide.html): revision 3.1 or later, 32 MB PSRAM, Secure Download Mode must not be enabled | documented |

`status: active` in the JSON means: the vendor still documents the board and no end-of-life notice was seen. It is not a stock check. 19 boards have `null` because no statement was read.

## Missing chips

- **ESP32-S31:** two RISC-V cores, 2.4 GHz Wi-Fi 6, Bluetooth 5.4 with classic, 802.15.4, **Gigabit Ethernet MAC**, up to 60 GPIOs; supply promised for 12 years from 2026; supported by ESP-IDF v6.1.1; Secure Boot V2 with RSA-3072 and 3 keys ([news](https://www.espressif.com/en/news/ESP32_S31_Mass_Production), [longevity page](https://www.espressif.com/en/products/longevity-commitment), [secure boot](https://docs.espressif.com/projects/esp-idf/en/stable/esp32s31/security/secure-boot-v2.html), documented). With wired Ethernet it is of interest for the cabinet. First board to add: [ESP32-S31-Function-CoreBoard-1](https://docs.espressif.com/projects/esp-dev-kits/en/latest/esp32s31/esp32-s31-function-coreboard-1/user_guide.html) (16 MB flash, 16 MB PSRAM, RJ45, 40-pin header J2; the guide links a dimension drawing). Its pins are not recorded yet, and the data sheet is still marked preliminary (reported).
- **ESP32-H4, ESP32-H21:** boards ESP32-H4-DevKitC-1 and ESP32-H21-DevKitM-1 are listed by the vendor; ESP32-H4 is only a preview in ESP-IDF ([compatibility list](https://github.com/espressif/esp-idf/blob/master/COMPATIBILITY.md), documented). Wait.
- **ESP32-E22:** a radio co-processor without its own board in the list. Leave out.

## How to read the JSON

- Millimetres from the top left corner, component side; `orientation` says how the board lies. Parts that overhang have negative values.
- `x`/`y` of a header is the centre of pin 1; the next pins follow `direction` at `pitch_mm`. Double rows are explained in `layout`.
- `gpio: null` means no GPIO (supply, reset, not connected). Names are those printed on the board or in the vendor table.
- Fields added to the requested shape: `status_basis`, `evidence`, `geometry_basis`, `orientation`, `internal_pins`, `variants`, `not_usable_note`, `size.basis`, and `kind`/`layout` on headers.
- Sizes are confirmed for 46 boards. Where `confirmed` is false the size is measured or reported. Most part positions of other vendors are measured in vendor pictures, error about 0.3 to 0.5 mm.

## Checks

- Pass: file parses, 58 unique ids, no gap in the pin numbers, every GPIO exists on its chip, no main header runs over the edge.
- Pass: the pin rows of all 14 entries for Espressif boards were compared with the pin tables of the user guides, by script. One row differs only in names: ESP32-C5 prints `TX0`, `RX0` and `N/15` where the table says `TX`, `RX` and `NC/15`.
- Second check on 2026-12-29 by another reader: 31 boards compared with vendor tables and pictures (pin rows; for cabinet devices the internal pin maps). No wrong pin order and no wrong GPIO number was found. Corrected: PSRAM pin GPIO15 on the two ESP32-C5 boards of other vendors, WROVER pins and supply warning of ESP32-POE, state of the P4 board, battery monitor of the Feather, RS232 of KC868-A6. Strapping, input-only and flash pins agree with the chip in all 58 entries.
- Not checked: any real board; the positions against a second source; the DXF licences.

## Risks and open questions

1. Order of NO, COM and NC is not confirmed on any relay board, and the input labels of KC868-A16 and A6 are not readable. These terminals are recorded as connectors without pins.
2. Conflicts between sources, all named in `gaps`: NORVI expansion port, LILYGO T-Relay text against picture, T-CAN485-C5 card select, Arduino RGB colours.
3. ESP32-S3-DevKitC-1 has its RGB LED on GPIO48 (v1.0) or GPIO38 (v1.1). The version must be asked for, it cannot be read over the network.
4. Industrial Shields: GPIO table needed from the vendor (their pages refused access).
5. ESP32-C6: the datasheet counts 30 GPIOs, the ESP-IDF page 31. Our list uses the datasheet.
6. Should clones be offered under their own names ("ESP32 DevKit, 30 pins, unknown maker") so that nobody trusts a drawing of another board?
