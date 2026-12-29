# Raspberry Pi boards and devices built on them

As of 2026-12-29. Data file: `iot-boards-raspberry.json` (50 entries, 91 headers, 2756 pins). No board was in our hands: nothing here is tested on hardware.

## Recommendation

1. **Treat a Raspberry Pi as a Linux computer, a Pico as a microcontroller.** Everything with Linux gets the same path: SSH or an agent, files, packages, system health. Pico goes with the ESP boards: firmware image over USB or SWD.
2. **Use one 40-pin drawing for all models from A+ to 500+.** The pin order is the same. What changes is the function table (three chips) and where the header sits.
3. **Find the GPIO chip by its label, never by its number.** Take the chip whose label contains `pinctrl`. On Raspberry Pi 5 the number changed from `gpiochip4` to `gpiochip0` ([kernel change 6144](https://github.com/raspberrypi/linux/pull/6144), documented).
4. **Read pins with `pinctrl get` for a view on demand, not as a permanent monitor, and never by requesting lines.** It reads the registers past the kernel drivers, so it does not reserve the line. But the same tool can also set pins, it needs root or access to `/dev/gpiomem*`, and Raspberry Pi calls it a debugging tool that is not meant for production software. Allow exactly `pinctrl get` and block everything else. For permanent monitoring let the user's program or our agent publish the states. A request through libgpiod is exclusive and disturbs or fails against the user's program ([GPIO white paper](https://pip-assets.raspberrypi.com/categories/685-app-notes-guides-whitepapers/documents/RP-006553-WP-2-A%20history%20of%20GPIO%20usage%20on%20Raspberry%20Pi%20devices,%20and%20current%20best%20practices.pdf), documented).
5. **Draw first:** 4B, 5, 3B+, Zero 2 W, Pico 2 W, Compute Module 5 with its IO board, RevPi Connect 5, RevPi DIO. Models 1 A and B come last: their connector positions are unknown.
6. **On Revolution Pi read inputs through the process image of piControl,** not through a GPIO chip.

## What differs

"Current OS" is Raspberry Pi OS on Debian 13 with kernel 6.18 (images of 24 and 25 December 2026). All models still receive it, but the older ones only as 32-bit ([download page](https://www.raspberrypi.com/software/operating-systems/), documented).

| Model | Chip | Network | Current OS | GPIO chip (label) | Boots from |
|---|---|---|---|---|---|
| 1 A, 1 B | BCM2835 | A none, B 100 Mbit/s | 32-bit | `pinctrl-bcm2835` | full-size SD |
| 1 A+, 1 B+ | BCM2835 | A+ none, B+ 100 Mbit/s | 32-bit | `pinctrl-bcm2835` | microSD |
| 2B | BCM2836, later BCM2837 and BCM2837B0 | 100 Mbit/s | 32-bit | `pinctrl-bcm2835` | microSD; from rev 1.2 also USB and network after an OTP bit |
| 3B | BCM2837, later BCM2837B0 | 100 Mbit/s, Wi-Fi 2.4 GHz | 64-bit | `pinctrl-bcm2835` | microSD; USB and network after an OTP bit |
| 3B+ | BCM2837B0 | Gigabit over USB 2.0, Wi-Fi | 64-bit | `pinctrl-bcm2835` | microSD, USB, network |
| 3A+ | BCM2837B0 | Wi-Fi only | 64-bit | `pinctrl-bcm2835` | microSD; USB after an OTP bit; no network boot |
| Zero, Zero W | BCM2835 | none / Wi-Fi 2.4 GHz | 32-bit | `pinctrl-bcm2835` | microSD |
| Zero 2 W | RP3A0 | Wi-Fi 2.4 GHz | 64-bit | `pinctrl-bcm2835` | microSD, USB; no network boot |
| 4B, 400 | BCM2711 | Gigabit, Wi-Fi | 64-bit | `pinctrl-bcm2711` | microSD, USB, network, HTTP |
| 5, 500, 500+ | BCM2712 with RP1 | Gigabit, Wi-Fi | 64-bit | `pinctrl-rp1` | microSD, USB, NVMe, network, HTTP |
| CM1 | BCM2835 | none on the module | 32-bit | `pinctrl-bcm2835` | eMMC |
| CM3, CM3+ | BCM2837, BCM2837B0 | none on the module | 64-bit | `pinctrl-bcm2835` | eMMC, or SD (Lite) |
| CM4, CM4S | BCM2711 | CM4 Gigabit, Wi-Fi as option; CM4S none | 64-bit | `pinctrl-bcm2711` | eMMC or SD, USB; CM4 also NVMe |
| CM5 | BCM2712 with RP1 | Gigabit, Wi-Fi as option | 64-bit | `pinctrl-rp1` | eMMC or SD, NVMe, USB, network |
| CM Zero | BCM2837 | Wi-Fi as option | not named on the download page | `pinctrl-bcm2835` (inferred from the chip) | eMMC or SD |
| Pico, Pico W | RP2040 | none / Wi-Fi 2.4 GHz | no Linux | none | on-board flash, UF2 over USB |
| Pico 2, Pico 2 W | RP2350 | none / Wi-Fi 2.4 GHz | no Linux | none | on-board flash, UF2 over USB |

Sources, documented: [boards](https://www.raspberrypi.com/documentation/computers/sbcs.html), [Zero](https://www.raspberrypi.com/documentation/computers/zero.html), [keyboards](https://www.raspberrypi.com/documentation/computers/keyboard-computers.html), [Compute Modules](https://www.raspberrypi.com/documentation/computers/compute-module.html), [Pico](https://www.raspberrypi.com/documentation/microcontrollers/pico-series.html), [boot modes](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html), [CM Zero data sheet](https://pip-assets.raspberrypi.com/categories/1286-raspberry-pi-compute-module-zero/documents/RP-009251-DS-3-cm0-datasheet.pdf).

## What this means for OTCenter

- **SSH is off in a new image.** A file named `ssh` in the boot partition switches it on ([documentation](https://www.raspberrypi.com/documentation/computers/configuration.html), documented). First contact therefore needs a prepared card or somebody at the device.
- **Remote reinstallation without touching the device** is possible only with wired network boot or HTTP boot, or with an A/B layout that we build ourselves. No model boots over Wi-Fi (documented). Zero models and A models cannot be recovered over the network alone.
- **Do not set OTP bits.** USB and network boot on 2B, 3B and 3A+ need a permanent bit (documented). OTCenter should report this and never write it.
- **Two CPU builds are not enough for all models.** BCM2835 is ARMv6 and cannot run ARMv7 or 64-bit programs. Agent targets are 64-bit ARM, 32-bit ARMv7 for 2B rev 1.1, and ARMv6 for 1, Zero and CM1. Suggestion: support 64-bit models first.
- **Serial console:** on Raspberry Pi 5 it is on the 3-pin connector between the HDMI sockets, on older models on GPIO14 and GPIO15 (documented). Pins 8 and 10 may be busy.
- **GPIO is 3.3 V and not 5 V tolerant** (documented). 24 V signals need an industrial device or an interface board. The drawing should say so beside the header.
- **Current per GPIO differs by chip.** Raspberry Pi names a drive strength of at most 16 mA for BCM2835, BCM2836, BCM2837 and RP3A0, 8 mA for BCM2711 (4, 400) and 12 mA for RP1 (5, 500, 500+); 50 mA for all pins together ([source text](https://github.com/raspberrypi/documentation/blob/master/documentation/asciidoc/computers/raspberry-pi/gpio-on-raspberry-pi.adoc), [RP1 peripherals](https://pip-assets.raspberrypi.com/categories/892-raspberry-pi-5/documents/RP-008370-DS-1-rp1-peripherals.pdf), documented). The same page also says "16 mA" for every pin in general; use the lower value.
- **Pico 2 and Pico 2 W can show a false "high".** On chip stepping RP2350 A2 a floating input, or one with only the internal pull-down, can stay at about 2.2 V (erratum RP2350-E9, [data sheet](https://pip-assets.raspberrypi.com/categories/1214-rp2350/documents/RP-008373-DS-2-rp2350-datasheet.pdf), documented). Show such a pin state with a note.
- **Restoring a RevPi image:** devices with a new clock chip, planned from March 2027, need the image Trixie 13.1 or Bookworm 12/2026 or later ([downloads](https://revolutionpi.com/de/support/downloads), documented). An older backup will not fit such a replacement device; store the image version with every backup.
- **GPIO0 and GPIO1 are reserved** for the HAT identification EEPROM (documented). Do not offer them as free pins.

## Status and service life

| Item | Fact | Status |
|---|---|---|
| Raspberry Pi 5, CM5, Pico 1 series | until at least January 2036 | documented |
| 4B, 500, CM4, CM4S | until at least January 2034 | documented |
| 500+ | until at least January 2035 | documented |
| Pico 2 series | until at least January 2040 (an older data sheet says 2028) | documented, sources differ |
| 3B+ | January 2030 on the product page, January 2028 in the product guide | unclear |
| 3B, CM1, CM3+ | until at least January 2028; CM1 not for new designs | documented |
| 400 | no date on the product page, still offered | unclear |
| 2B rev 1.1 and 1.2 | end of life, last deliveries 30 June 2026; rev 1.3 continues ([notice](https://pip-assets.raspberrypi.com/categories/1283-eol-notices/documents/RP-009284-PC-3-Raspberry%20Pi%202%20Model%20B%20revision%201.1,%201.2.pdf)) | documented |
| CM3, CM3 Lite | end of life, last deliveries 30 June 2026, replaced by CM3+ ([notice](https://pip-assets.raspberrypi.com/categories/1284-eol-notices/documents/RP-009286-PC-3-OBS2_%20Raspberry%20Pi%20Compute%20Module%203%20and%20Raspberry%20Pi%20Compute%20Module%203%20Lite.pdf)) | documented |
| reTerminal DM | marked discontinued in the [shop](https://www.seeedstudio.com/ReTerminal-DM-p-5616.html) | documented |
| OnLogic FR202 | discontinued ([page](https://www.onlogic.com/store/fr202/)); FR201 is still offered | documented |
| RevPi Compact | discontinued according to a distributor, no notice of the manufacturer | reported |

Newer than the list in the request and included: Compute Module Zero, Smart Display Module (29 September 2026), Touch Display 2 in 5 and 10 inch. The news page showed no new board in November or December 2026.

Left out because only secondary sources were found: Seeed reComputer Industrial R2000 (CM5). Left out because discontinued: OnLogic FR202.

## How to read the JSON

- Same structure as `iot-boards-esp.json`. Additional keys: `ethernet`, `boot`, `boot_control` (pins or links that force the USB loader; there are no strapping GPIOs on these boards), `os`, `gpio_chip`, `production_until`, `notes`, and `x`, `y` for each pin where known.
- Millimetres from the top left corner, component side. `x`, `y` of a header are the centre of pin 1. A small negative value means that the part stands over the edge.
- The 40-pin header stands on 2.54 mm spacing: odd pins in the lower row, even pins at the board edge. For double rows use the `x`, `y` of the pins; `direction` alone is not enough. For terminals `direction` gives the way from pin 1 to the next pin, seen from the front; 20 terminals said "left" where the vendor pictures show left to right, this was corrected on 2026-12-29.
- `ALT0` to `ALT5` are functions of BCM2835 and BCM2711; `a0` to `a8` are functions of RP1. The same pin has different alternatives on Raspberry Pi 5.
- Compute Module pins 1 to 200 are drawn as seen through the module from the component side, because the connectors are underneath.
- `null` means that no source gives the value; `gaps` says what is missing. Ids follow `library/README.md` (vendor, family, model with dots); the ESP file uses dashes. Choose one form at import.

How the pin order was checked: the 40-pin list was compared by script with the nets in the official KiCad files of the [CM4 IO board](https://pip-assets.raspberrypi.com/categories/1210-design-files/documents/RP-008173-DS-1-CM4IO-KiCAD.zip) and the [CM5 IO board](https://pip-assets.raspberrypi.com/categories/1098-design-files/documents/RP-008099-DD-1-CM5%20IO%20Board,%20revision%202,%20KiCAD%20files..zip): no difference. All 200 pins of CM4 and CM5 were compared the same way: only spellings differ. The JSON was checked for parsing, unique ids, pin numbers without holes, two pins at one place, parts outside the board, and source addresses that were really read.

Second check on 2026-12-29 by another reader: all 200 pins of CM5 against the data sheet, all functions `a0` to `a8` of the 40-pin header against the RP1 document, the same 40-pin order in all entries that have it, and the terminals of RevPi Connect 5, Connect 4, Connect S, DIO, AIO and Flat S and of reComputer R1100 (pins 1 to 6 and power) against the vendor pictures: no wrong pin. Not checked again: CM4, CM4S, CM3, CM1 and CM Zero pins, the terminals of FR201, reTerminal DM and Strato Pi Max, the positions of parts.

## Risks

- **Terminals of industrial devices** were read from pictures and tables of the manufacturers. RevPi Connect S is contradictory (the text says IN+ and IN-, the print says ground symbol and IN). Show "compare with the print on the device" beside these drawings.
- **CM Zero pins 124 to 132:** names and descriptions in the data sheet are shifted against each other. Do not wire the SD signals from this list.
- **Positions measured from drawings** (4B, 3B, 3B+, 3A+, 5, Zero models) come from the vector data of the official drawings, not from printed dimensions. Good for a drawing, not for a housing.
- **Pico and Pico W parts** are measured in the official Fritzing files; the header positions come from the dimensioned figures of the Pico 2 boards with the same format.
- **Board colour "green"** is general knowledge, not a sourced value. The colours of Pico and Pico W can be taken from the Fritzing files.

## Open questions

1. Which of the two LEDs is PWR and which is ACT on B+, 2B, 3B, 3B+, A+ and 3A+? A look at one real board settles it.
2. Which RUN pad is ground, and which pad pair on Zero and Zero W is RUN and which is TV?
3. Where is pin 1 on the rear header of the 400, 500 and 500+? The drawing must not show pin numbers there until this is known.
4. Positions of the connectors on 1 A and 1 B, and the pin order of P5.
5. J17 (fan) on the CM4 IO board: which of pins 3 and 4 is tacho?
6. In which order do the rows of the double-row terminals on reComputer R1100 and reTerminal DM stand, seen from the front?
7. Functions of GPIO28 to GPIO45 on the SODIMM modules: the table must be read again from the page image.
8. Order codes of the single-board computers.
