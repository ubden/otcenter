# Live pins, health, backup and program loading: Raspberry Pi, ESP and PLC terminals

As of 2026-12-29. Nothing here was tried on hardware or run against a simulator. Status words: **documented** = read in a primary source; **reported** = secondary source or search extract only; **unclear** = not settled; **design** = our own proposal or inference, no source claims it.

**Second reading, same day, by somebody who did not write this note.** Corrections are in the text; section 8 lists what was confirmed, corrected and not checked again. The tree has moved since the first writing: FATEK and LS can read pins now.

## Recommendation

1. **One pin model for all three worlds.** Extend the existing `IoPoint` / `IoReport` in `crates/otc-core/src/io.rs`; do not start a second model. Add kind, quality, holder, time and a third source, "reported by firmware". The terminal position stays in the library, not in the driver (section 1).
2. **Raspberry Pi: read with the fixed command `pinctrl get`, add the holder of each line from the kernel, never request a line.** Reading registers neither claims nor changes a pin. Requesting a line does claim it.
3. **Raspberry Pi: let `otc-bridge` become the agent, SSH is the fallback.** Its direction (device calls server), certificate pinning, local allow-list and hashed upload already fit. SSH with a restricted key and one fixed script covers devices where nobody wants an agent.
4. **ESP: pins exist only as far as the firmware tells them.** Read ESPHome and Tasmota devices as they are; give our own firmware template a small pin and health report. Without cooperating firmware show "not readable", never a guess.
5. **PLC: inputs and outputs can be read without writing on most brands.** The S7, Modbus, FINS, SLMP, FATEK and LS drivers in the tree already have `read_io`. Next: Siemens Web API, and held points on FATEK (command 43). M221, M340, M580, AC500 and Omron NX need something prepared by the owner of the program. Leave MicroLogix, SLC and PLC-5 out.
6. **Read pins only while somebody looks.** PLC at most once per second over one held connection, shared by all viewers; Raspberry Pi 0.5 to 1 s by agent; ESP pushes by itself.
7. **Backup of a Pi = files and package list every day, full image only offline or from an A/B system.** A plain copy of a mounted card is not a backup.
8. **Loading a program is a write.** It belongs to the separate writer with a maintenance permit, keeps the previous version on the device and returns to it when the new one does not report healthy.

## 1. One model for "a pin"

### What exists

`IoPoint` has `address`, `direction` (input, output, other), `analog`, `value`, `forced`, `function`. `IoReport` has `source` (process image, pin) and `points`. `IoRange::check` limits a request to 1024 points. This is a good base. Missing: kind beyond analog or digital, quality, who holds the pin, time, and a source for values that a firmware only claims.

### Proposal (design)

```rust
pub struct IoPoint {
    pub address: String,            // GPIO17, I0.3, X10, CIO0.05, DI3
    pub label: String,              // name given by the device: tag, line name, entity
    pub direction: Direction,       // Input, Output, Other
    pub kind: PointKind,            // Digital, Analog, Pwm, Bus   (replaces `analog`)
    pub value: Option<f64>,         // digital 0 or 1; analog raw unless `unit` is set
    pub unit: String,               // "", "mV", "%"
    pub quality: Quality,           // Good, NoValue, NotConfigured, Frozen
    pub forced: Option<bool>,       // None: the protocol does not tell
    pub function: String,           // "I2C1 SDA"
    pub holder: String,             // program or driver that owns the pin, if known
}

pub struct IoReport {
    pub source: IoSource,           // ProcessImage, Pin, Firmware
    pub read_at: DateTime,          // clock of the server when the answer arrived
    pub outputs_disabled: Option<bool>,
    pub forcing_active: Option<bool>,
    pub points: Vec<IoPoint>,
}
```

| Field | ESP GPIO | Raspberry header pin | PLC terminal |
|---|---|---|---|
| name | ESPHome entity, Tasmota function, name in our template | kernel line name, or label typed by the user | tag from the Siemens Web API, else label typed by the user |
| terminal position | library: board pin to GPIO number | library: header pin 1 to 40 to GPIO number | library: terminal to default address; **must be editable per device** |
| direction | from firmware | from `pinctrl` function `ip` or `op` | from the address letter; unknown on Omron racks |
| kind | digital, analog, PWM, bus | digital, PWM, bus (no analog inputs on the header) | digital, analog |
| value | what the firmware reports | level at the pad | process image, or tag at the I/O update rate |
| quality | `NoValue` if the input path is off | `NoValue` when `pinctrl` prints `--` | `Frozen` in STOP where the image is not refreshed |
| forced | never; there is no forcing | never | FINS and FATEK per point; LS and Logix globally; others `None` |
| holder | not applicable | consumer from the kernel | not applicable |
| time | arrival time; device time only as extra | arrival time | arrival time |

Rules for the interface:

- The time is per report because each report is one read. Age is computed from `read_at`; do not store "stale" as a state. A picture older than three intervals turns grey.
- A light in the drawing may be lit only from a report that is fresh and `Good`. `docs/mimari.md` says today that input and output lights are never lit because they are not read; that sentence has to change to this rule.
- Say where the value comes from: "as the program sees it", "level at the pin", "as the firmware reports it". An energised output in the process image does not prove 24 V at the terminal: fuse, load supply and relay contact are not measured.
- `Pwm` and `Bus` pins: show the function, not the momentary level. A sampled level of an I2C line means nothing.

### How often

| Device | While somebody looks | In the background |
|---|---|---|
| Raspberry Pi with agent | 0.5 to 1 s | off |
| Raspberry Pi over SSH | 1 to 2 s, one held session | off |
| ESPHome | push; it sends on change | off, or the MQTT stream if the user has one |
| Tasmota | 2 s with `GPIORead`, or push over MQTT | device sends state every 300 s by default |
| Own ESP firmware | on change, at most 5 per second, plus one full report every 10 s | one full report per minute, with health |
| PLC, Ethernet in the CPU | 1 s, all points in as few block reads as possible | off |
| PLC, small or shared channels (LS XGB, M221 family, CP1L option board) | 2 s | off |

These numbers are design, resting on the load facts in section 4. Signals shorter than the interval are missed. This is a view for service work, not a recorder and not a safety function.

**Consequence for the code:** all six drivers open a connection for each `read_io` call. The server (`crates/otc-server/src/pins.rs`) already shares one reading between all viewers, for 1.5 s, and leaves a device alone for 10 s after a failure. That still means a new connection every 1.5 s. For the live view, hold one connection per device in the server and close it about 10 s after the last viewer leaves. A pause of 30 s after a refused connection (section 4.3) is still to be built in; today it is 10 s.

## 2. Raspberry Pi with Linux

### 2.1 Reading pins

| Way | Claims the pin? | Gives | Verdict |
|---|---|---|---|
| `pinctrl get` | no | function, pull, drive, level | **use** |
| `GPIO_V2_GET_LINEINFO_IOCTL` | no | name, holder, direction, bias; **no value** | **use in addition** |
| `gpioget`, libgpiod request | yes, exclusive | value | do not use on pins of the user |
| `/sys/class/gpio` | yes (export) | value | deprecated, do not use |
| `raspi-gpio` | no | like `pinctrl` | dead, replaced by `pinctrl` |
| `pigpio` | takes hardware | value, waveforms | does not run on Pi 5, do not use |

Facts:

- `pinctrl` works on all Raspberry Pi computers, talks to the hardware directly and bypasses kernel drivers. The vendor describes it as a **debugging tool for development, not for production software**. The same paper says libgpiod access is exclusive while held, sysfs GPIO is deprecated, pigpio and RPi.GPIO do not support Pi 5. Documented: [GPIO white paper, August 2025](https://pip-assets.raspberrypi.com/categories/685-app-notes-guides-whitepapers/documents/RP-006553-WP-2-A%20history%20of%20GPIO%20usage%20on%20Raspberry%20Pi%20devices,%20and%20current%20best%20practices.pdf).
- The same paper also calls it the only officially supported way of direct access to the GPIOs, on all models. Our use is a diagnostic view on request, which is close to its purpose, but the warning must be known to whoever decides.
- Line printed by `get`, from the source: `<number>: <function> [<drive>] <pull> | <hi, lo or --> // <name> = <function name>`. The drive appears for outputs only. Documented in [pinctrl.c](https://github.com/raspberrypi/utils/blob/master/pinctrl/pinctrl.c); not seen from a real board.
- `pinctrl` needs root, or membership in group `gpio` on Raspberry Pi OS, where a udev rule opens `/dev/gpiomem*`. Its `poll` mode follows signals up to a few hundred kHz, so one snapshot is far faster than our interval. Licence BSD-3-Clause. Documented: [README](https://github.com/raspberrypi/utils/tree/master/pinctrl), [licence](https://raw.githubusercontent.com/raspberrypi/utils/master/LICENCE).
- **Danger:** without a keyword `pinctrl` guesses between `get` and `set`; `pinctrl 17 dh` drives a pin. Always send the full literal command `pinctrl get`, never anything assembled from user input. Documented in [pinctrl.c](https://github.com/raspberrypi/utils/blob/master/pinctrl/pinctrl.c).
- **The right to read is the right to write.** The tool maps the registers readable and writable, also for `get`; only the code path does not write ([gpiolib.c](https://github.com/raspberrypi/utils/blob/master/pinctrl/gpiolib.c), documented). An account in group `gpio` can switch outputs. The protection is the fixed command, not the group.
- Level `--` means the input buffer of the pad is switched off (seen in the RP1 code for Pi 5). Report `NoValue`, not 0. Documented in [gpiochip_rp1.c](https://github.com/raspberrypi/utils/blob/master/pinctrl/gpiochip_rp1.c).
- The kernel call for line information works on lines in use and returns name, consumer and flags for used, input, output and bias, but never the value. Documented: [ioctl](https://docs.kernel.org/userspace-api/gpio/gpio-v2-get-lineinfo-ioctl.html), [structure](https://docs.kernel.org/userspace-api/gpio/chardev.html). To read a value a line must be requested, and a line in use answers "busy" ([line request](https://docs.kernel.org/userspace-api/gpio/gpio-v2-get-line-ioctl.html), documented).
- Pi 5: the header hangs on the RP1 chip. Find the chip by label `pinctrl-rp1`, not by number (see `iot-boards-raspberry.md`).
- libgpiod 2.3.1 is the newest seen in distributions ([Arch](https://archlinux.org/packages/extra/x86_64/libgpiod/), reported). We do not need it. For the kernel call from Rust there is `gpiocdev`, pure Rust, Apache-2.0 or MIT ([README](https://raw.githubusercontent.com/warthog618/gpiocdev-rs/master/README.md), documented); whether it exposes line information without a request was not confirmed. A direct call is a few lines.
- **Revolution Pi:** use the process image, not a GPIO chip. `piTest -d`, `-v` and `-r` only read, with `-1 -q` for a single bare value. These change something: `-w` and `-s` write, `-R` resets counters, `-x` resets the driver, `-S` **stops the exchange between process image and modules**, `--module` loads firmware ([piTest](https://revolutionpi.com/en/docs/pitest), documented). Allow only the first group, as exact strings: `-s` and `-S`, `-r` and `-R` differ only in upper and lower case.

### 2.2 Access: agent or SSH

**Can `otc-bridge` become the agent on ARM Linux?** By reading the code: yes, with work. Not compiled for ARM, not tested.

| Already right | Missing |
|---|---|
| Device calls the server over HTTPS only; nothing listens on the Pi | Message types for health, pins, services |
| Server certificate pinned by fingerprint, bearer key per device | Faster channel: today it asks every 15 s; pins need a held request or WebSocket while somebody looks |
| Only folders allowed on the device itself, whatever the server asks | systemd unit, own user, package or install script |
| Files go up as blobs addressed by SHA-256: usable for backup | Separate small part with group `gpio`, so the network part has no pin rights |
| `cfg(unix)` handled, configuration file with mode 0600 | Builds for ARM |

- `lib.rs` promises that the bridge never writes. Keep that promise: program loading must be a second, separately installed part that is off by default and must be allowed on the device.
- Rust targets: `aarch64-unknown-linux-gnu` is tier 1; musl on aarch64 and the ARMv7 and ARMv6 hard-float targets are tier 2 ([platform support](https://doc.rust-lang.org/nightly/rustc/platform-support.html), documented). A static musl build for aarch64 first; ARMv7 and ARMv6 later.
- `rustls` uses `ring`, which needs a C compiler for the target ([BUILDING.md](https://raw.githubusercontent.com/briansmith/ring/main/BUILDING.md), documented). From Windows, `cargo-zigbuild` with Zig supplies one; it is MIT, targets Linux and macOS ([README](https://github.com/rust-cross/cargo-zigbuild), documented). That `ring` builds this way was not confirmed.

**SSH fallback.** `authorized_keys` accepts `restrict` (no forwarding, no terminal, also future limits), `command="..."` (the client cannot choose the command) and `from="..."` ([sshd](https://man.openbsd.org/sshd.8), documented). Proposed line (design):

```
restrict,from="<server address>",command="/usr/local/lib/otcenter/read" ssh-ed25519 AAAA...
```

The script compares `SSH_ORIGINAL_COMMAND` with a short list (`pins`, `health`, `packages`, `files <n>`) and never passes it to a shell. The account is separate, in groups `gpio` and `video`, without sudo. The file must belong to root, otherwise the account can rewrite its own restriction. SSH is off in new images, so the first contact needs a prepared card or a person on site.

### 2.3 Health

| Value | Source | Status |
|---|---|---|
| Undervoltage, throttling | `vcgencmd get_throttled`: bit 0 undervoltage now, 1 frequency capped, 2 throttled, 3 soft temperature limit; bits 16 to 19 the same "since boot" | [documented](https://www.raspberrypi.com/documentation/computers/os.html) |
| Undervoltage, without the tool | hwmon `rpi_volt`, `in0_lcrit_alarm`; the page lists only models up to 3B+ | [documented](https://docs.kernel.org/hwmon/raspberrypi-hwmon.html) |
| Temperature | `vcgencmd measure_temp`; throttling is progressive from 80 to 85 °C, 3B+ has a soft limit at 60 °C | [documented](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html) |
| Supply voltage, Pi 5 | `vcgencmd pmic_read_adc`, value `EXT5V_V` | [documented](https://www.raspberrypi.com/documentation/computers/os.html) |
| Undervoltage threshold 4.63 V | forum posts quoting the manual | [reported](https://forums.raspberrypi.com/viewtopic.php?t=290853) |
| eMMC wear | sysfs `life_time` (steps of 10 %) and `pre_eol_info` | [reported from kernel patches](https://lkml.iu.edu/2203.1/01941.html) |
| SD card wear | **no standard value found**; the kernel lists only manufacturer, date, name, serial number | [documented](https://docs.kernel.org/driver-api/mmc/mmc-dev-attrs.html) |
| Amount written | ext4 `lifetime_write_kbytes` | [documented](https://www.kernel.org/doc/Documentation/ABI/testing/sysfs-fs-ext4) |
| Disk, memory, clock synchronised, failed services, boot time | `/proc`, `statvfs`, `timedatectl`, `systemctl --failed` | design |

Judgement (design):

- Bits 0 to 3 set: degraded now. Bits 16 to 19: a warning with "since the last start", because they stay until reboot. Undervoltage is the most useful single check: it explains random crashes and damaged cards.
- SD card: warn on read or write errors in the kernel log, on a root file system that turned read-only, and show the written amount and the manufacturing date. **Do not show a percentage for SD cards.**
- A Pi and an ESP have no RUN or STOP. With `RunMode::Unknown` the present `HealthReport::assess` gives `Unknown`. Decision needed; proposal: a system that answers and has finished booting counts as running, a failed service is a diagnostic. Do not invent a STOP.

### 2.4 Backup and restore

**Why a copy of a mounted card is not safe.** The blocks are read over minutes while programs write. The copy mixes old and new blocks; directories, journal and databases may not match each other. The ext tools say plainly that an image of a file system in use is unlikely to be useful ([e2image](https://man7.org/linux/man-pages/man8/e2image.8.html), documented). `fsfreeze` gives a consistent state on ext4 but not on the FAT boot partition ([fsfreeze](https://man7.org/linux/man-pages/man8/fsfreeze.8.html), documented), and freezing the root for the length of a card read stops everything that writes, probably including the backup program itself (inference).

| Level | Content | How | When |
|---|---|---|---|
| A, default | `/boot/firmware`, `/etc`, chosen program and data folders, manually installed packages, enabled services, OS release, model, EEPROM version and settings | agent or SSH, tar stream into the content store | daily, on change |
| B, full image | whole card | device off: card in a reader, raw image as in `imaging-storage.md`; or A/B system: image the inactive slot | after commissioning, before large changes |
| C, live file image | all files into a new image file | user runs a known tool, we collect the file | only on request |

- Databases need their own dump or a stopped service during level A. The device settings name the services to stop; default is none.
- Restore level A: write the same Raspberry Pi OS version, install packages, put files back. **Do not copy back `/etc/fstab` and `cmdline.txt` unchanged:** they name partition identifiers of the old card (design, to be tested).
- Restore level B: write the image to a card at least as large, or over network boot on models that support it.
- A restore counts as proven only after a start from the new card.

| Tool | What | Licence | Use |
|---|---|---|---|
| [raspiBackup](https://github.com/framps/raspiBackup) | image or file backup of the running system, can stop services, to any mounted target | GPL-3.0 | may be called as a separate program; Pi 5 and Debian 13 support not stated |
| [rpi-clone](https://github.com/billw2/rpi-clone) | clones the running card to a second one | BSD-3-Clause | no word about databases; maintenance unclear |
| [RonR image-utils](https://github.com/seamusdemora/RonR-RPi-image-utils) | live files into an image, incremental | none stated | do not ship |
| [PiShrink](https://github.com/Drewsif/PiShrink) | shrinks a finished image file | not stated in the README | idea only |

All documented from the project pages.

**Boot EEPROM** (4B, 400, CM4 and later). Read the version with `rpi-eeprom-update` without arguments and keep it in the backup. **Run it without a terminal and not as root:** as root in a terminal it asks whether to install the update now. Exit code 1 means "update available", not a fault; 2 is a failure, 3 means frozen ([script](https://raw.githubusercontent.com/raspberrypi/rpi-eeprom/master/rpi-eeprom-update), documented). The settings come from `rpi-eeprom-config`; that it only prints them without arguments is not said in the README (unclear, try it). The system installs new versions by itself at start unless frozen, so a changed version is not an alarm; on CM4 and CM4S this is off by default. Never update it remotely in the first release: during an immediate update a power loss makes a recovery card necessary ([rpi-eeprom](https://github.com/raspberrypi/rpi-eeprom), [boot EEPROM](https://www.raspberrypi.com/documentation/computers/raspberry-pi.html), documented).

### 2.5 System images with two slots

Standard Raspberry Pi OS has one system partition. A failed system update then needs hands on the card. Two slots solve this but must be planned **before** the card is written.

| Way | Fact | Status |
|---|---|---|
| Firmware `tryboot` | `autoboot.txt` with `tryboot_a_b=1`, restart with `reboot "0 tryboot"`; the flag clears itself, so the **next restart** returns to the old slot. A system that hangs does not restart by itself: this needs the hardware watchdog (`kernel_watchdog_timeout`, off by default, and `RuntimeWatchdogSec` in systemd, off on Bookworm) | [documented](https://www.raspberrypi.com/documentation/computers/config_txt.html) |
| rpi-image-gen | official builder, BSD-3-Clause, no releases, layer with two read-only slots and a data partition; hosts Debian on arm64 | [documented](https://github.com/raspberrypi/rpi-image-gen), [layer](https://raspberrypi.github.io/rpi-image-gen/layer/image-rota.html) |
| RAUC | 1.15.2, LGPL; no official Raspberry Pi backend, an own script around `tryboot` is needed | [releases](https://github.com/rauc/rauc/releases), [Bootlin, May 2025](https://bootlin.com/?p=19769), documented |
| Mender | client Apache-2.0; client 6.1 of October 2026 supported, 5.0 out of support since September 2026; wants its own server | [versions documented](https://docs.mender.io/release-information/supported-releases), licence [documented](https://github.com/mendersoftware/mender); Pi 5 support unclear |
| SWUpdate | GPL-2.0; present version and Pi support not found | reported |
| Raspberry Pi Connect updates | vendor cloud, experimental, scripts run as root, checksum but no signature | [documented](https://www.raspberrypi.com/news/new-remote-updates-on-raspberry-pi-connect/) |

Recommendation: do not build system updates now. Update the user's program, not the operating system. If it is wanted later: `tryboot` plus RAUC with signed bundles, without a foreign server.

### 2.6 Programs

Design; the systemd facts are documented in [systemd.service](https://man7.org/linux/man-pages/man5/systemd.service.5.html).

1. Upload into `/opt/otcenter/apps/<name>/releases/<hash>/`, check SHA-256. The running version is untouched.
2. Switch the link `current` in one step, restart the systemd service.
3. Healthy means: service active for 30 s and, if the program supports it, `Type=notify` with `WatchdogSec`. systemd then also catches a program that hangs.
4. Not healthy: link back, restart, report. The decision is made **on the device**, so it works when the network is lost.
5. Keep three versions.

- The unit runs as its own user, not root, with `Restart=on-failure`. Too many failures within the start limit stop the restarts; show that as a fault.
- **Outputs:** a restart releases pins. On the Raspberry Pi kernel a level normally persists after the program ends, unless `strict_gpiod` is set (white paper above, documented). Other systems may differ. Ask for the maintenance permit and state that outputs may change.
- **Containers:** possible as a second type, started by image digest, with the previous digest kept. Not needed for the first release; Docker and Podman versions were not checked.
- **Compiling:** Python and Node.js need none. Rust and C from Windows need a cross toolchain (2.2). C and C++ against system libraries are simpler to build on the Pi or in an ARM container; not examined further.

### 2.7 Pico (RP2040, RP2350)

- Not a computer: it belongs to the ESP path. Pins and health only from its firmware.
- First load over USB in BOOTSEL mode with a UF2 file or `picotool` (BSD-3-Clause, ready for Windows). `picotool save -a` reads the whole flash back: a real backup. `-f` puts a running device into load mode only if its program contains the SDK's USB support ([picotool](https://github.com/raspberrypi/picotool), [licence](https://raw.githubusercontent.com/raspberrypi/picotool/master/LICENSE.TXT), documented).
- Over Wi-Fi: the official example is for RP2350 only. Two partitions; a new image must confirm itself within 16.7 s or the chip returns to the old one. It checks hashes but describes no authentication, TCP port 4242 ([ota_update](https://raw.githubusercontent.com/raspberrypi/pico-examples/master/pico_w/wifi/ota_update/README.md), documented). Use it as a pattern, with signing added.
- RP2040 has no partition support in its boot ROM ([Sming](https://sming.readthedocs.io/en/latest/_inc/Sming/Arch/Rp2040/README.html), reported). Offer Wi-Fi loading for Pico 2 W only.

## 3. ESP32 and ESP8266

### 3.1 Pins

There is no way to ask an unknown firmware for pins over the network.

| Firmware | Transport | Pins | Limits |
|---|---|---|---|
| ESPHome 2026.12.3 | native API, TCP 6053, Protobuf, Noise encryption with a 32-byte key | entity states, pushed on change | **No message carries the GPIO number.** It must come from the YAML that built the firmware |
| Tasmota 16.1.0 | MQTT or HTTP | `GPIO` lists the functions of the configurable GPIOs, `GPIO 255` (**not on every version, see below**) of all of them, `GPIORead` the levels of the configured ones | the same commands with a value write; HTTP puts the password into the URL. MQTT with TLS exists in the ESP32 builds, **not in the standard ESP8266 builds** ([MQTT](https://tasmota.github.io/docs/MQTT/), documented): there the MQTT password crosses the network in clear text |
| Own template | MQTT over TLS | everything the template declares | only for devices we built |
| Firmata 2.8.0 | serial or TCP | capability, mode and state of every pin | remote control by design, no security layer seen; bench use only |

Sources, documented: ESPHome [API](https://esphome.io/components/api/), [frames](https://developers.esphome.io/architecture/api/protocol_details/), [messages](https://raw.githubusercontent.com/esphome/esphome/dev/esphome/components/api/api.proto), [releases](https://github.com/esphome/esphome/releases); Tasmota [commands](https://tasmota.github.io/docs/Commands/), [MQTT](https://tasmota.github.io/docs/MQTT/), [releases](https://github.com/arendst/Tasmota/releases); [Firmata](https://github.com/firmata/protocol/blob/master/protocol.md).

**ESPHome, allow-list (design):** hello 1, disconnect 5 and its answer 6, ping 7 **and its answer 8**, device info 9, list entities 11, subscribe states 20. Ping and disconnect go both ways ([messages](https://raw.githubusercontent.com/esphome/esphome/dev/esphome/components/api/api.proto), documented): the device asks too, and a list without 6 and 8 would leave it without an answer. The device may also ask for the time (36); do not answer, 37 would set its clock. Everything else is blocked, above all every `*CommandRequest`, `ExecuteServiceRequest` 42 and `ButtonCommandRequest` 62. The password login is gone since 2026.1.0; require the encryption key.
**Trap:** by default an ESPHome device **restarts after 15 minutes without an API client** (documented). A device built by OTCenter that is only looked at now and then would restart all day. Set `reboot_timeout: 0s` in our YAML. Client limit: 5 on ESP32, 4 on ESP8266.

**Tasmota, allow-list (design):** the exact strings `Status 0` to `Status 13`, `State`, `GPIO`, `GPIORead`. **`GPIO 255` is not always a question:** an ESP32 with 14.4.0 to 14.5.0 stores 255 as the function of pin 1 (relay 32) and restarts when pin 1 is free in its template (read in the source code, not tried). The driver sends it only after the board has reported an ESP8266/ESP8285 or version 14.6.0 or later. Up to 14.5 the answer is `{"224":"Relay1"}`, from 14.6 on `{"Relay1":224}`. `GPIORead` exists from 13.3. `Status 0` covers 1 to 11 only; ask for the crash record with `Status 12`. `GPIOs 255` is another command: it lists what can be assigned, not what is. No free text, no `Backlog`, no `GPIO<n> <value>`, `Template` or `Module` with a payload. Prefer MQTT. Never publish with the retain flag: a retained power message overrides the power-on state and switches relays by itself (documented).

**Own template:** ESP-IDF returns the configuration of a pin (direction, pull, function, drive). `gpio_get_level` **always returns 0 when the input path is off** ([GPIO](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/peripherals/gpio.html), documented). The template must therefore report `NoValue` in that case, and for a pure output the value it last wrote. Expander chips on cabinet boards need their own entries, addressed as `<chip>.<n>`.

**Licences:** Tasmota is GPL-3.0 ([text](https://raw.githubusercontent.com/arendst/Tasmota/development/LICENSE.txt)); the C++ part of ESPHome, which ends up in the device, is GPL-3.0, the Python part MIT ([text](https://raw.githubusercontent.com/esphome/esphome/dev/LICENSE)). Documented. Talking to such devices is no problem. Handing out firmware built from them brings the duty to provide the source.

### 3.2 Health

| Value | ESP-IDF | ESPHome | Tasmota |
|---|---|---|---|
| Free heap | `esp_get_free_heap_size` | `debug`: `free` | `Status 4` |
| Smallest heap since start | `esp_get_minimum_free_heap_size` | `debug`: `min_free` (not on ESP8266) | not found |
| Largest free block | `heap_caps_get_largest_free_block` | `debug`: `block` | not found |
| Reason of the last reset | `esp_reset_reason` | `debug`: `reset_reason` | `Status 1` (reported) |
| Signal, uptime | firmware | own sensors, must be in the YAML | `Status 11` |
| Crash | core dump partition | log | `Status 12` |

Sources, documented: [system API](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/misc_system_api.html), [heap](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/heap_debug.html), [ESPHome debug](https://esphome.io/components/debug/), Tasmota commands.

- Reset reasons worth a warning: panic, the three watchdogs, brownout, power glitch, CPU lockup. Brownout is to the ESP what undervoltage is to the Pi.
- Falling smallest heap over days means a memory leak. Free heap alone says little.
- With a core dump partition the firmware can check, read and erase the dump and give a summary with the panic reason, call trace and the hash of the program that crashed ([header](https://raw.githubusercontent.com/espressif/esp-idf/master/components/espcoredump/include/esp_core_dump.h), documented). Upload it once, match the hash with the kept build, then erase. A dump contains memory and may contain passwords: treat it like a secret.

### 3.3 Backup and program

- **The backup of an ESP is the build:** source or YAML, exact tool versions, the binary with its hash, the partition table and the settings. Keep these at every load.
- The flash of a foreign device can be read over USB with `esptool read-flash` ([esptool](https://docs.espressif.com/projects/esptool/en/latest/esp32/esptool/basic-commands.html), documented), not over the network. An encrypted flash gives no usable content; report `Protected`, do not try to get around it. A flash image contains Wi-Fi passwords.
- Loading over the network: two program partitions and `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE`, which is off by default. A new program that does not confirm itself before the next reset is dropped and the old one starts ([OTA](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/ota.html), documented). Confirm only after Wi-Fi **and** the connection to OTCenter work; otherwise a program with a wrong network setting confirms itself and is lost.
- Outputs move during a restart. Same maintenance permit as for the Pi.

## 4. PLC inputs and outputs

### 4.1 Table

"In the tree" means the code and its tests exist; they were not run for this note.

| Family | Read by | Terminal and address | Forced? | Needs or refuses | Work |
|---|---|---|---|---|---|
| S7-300/400 | S7 communication, areas 81 (I) and 82 (Q) | `I0.0`, `Q0.0`, start address from hardware configuration | not told | protection level may refuse (not looked up for this note) | in the tree |
| S7-1200/1500 by S7 | same | same | not told | **Only with "Permit access with PUT/GET" set in the CPU.** Refusal 8104. S7-1500R/H not at all | in the tree; do not ask users to switch it on |
| S7-1500 from V2.8, R/H from V4.1 (`Browse`) and V4.2 (`Read`), 1200 G2, 1200 first generation from V4.5 | **Web API** `PlcProgram.Browse` and `PlcProgram.Read` | `Browse` returns name and address of each I/O tag | not told | web server on, user with the right `read_value`, which is enough for both; only terminals that have a tag | **new, preferred for these CPUs**; for R/H the only way if PUT/GET is missing there, as the row above says (source: python-snap7, not Siemens) |
| Mitsubishi Q, L, iQ-R, FX5 | SLMP 0401, X = 9C, Y = 9D | Q, L, iQ-R hexadecimal (`XF`, `X10`); FX5 octal (`X7`, `X10`) | not told | SLMP port set in the project | in the tree |
| Omron CS, CJ, CP1 | FINS 0101, area F0 (word with forced state) | CP1: inputs from `CIO0.00`, outputs from `CIO100.00`; racks by unit | **yes, per point** | FINS open | in the tree |
| Omron NJ, NX | not by FINS addresses | variables | unclear | | later |
| FATEK FBs, B1 | 44 (levels), 43 (held points) | `X0`, `Y0`, decimal | **yes, per point**, by 43 (1 = held) | station number, port 500 | levels by 44 in the tree; 43 is missing, so the driver reports "not told" |
| LS XGK, XGB | 0054, bytes `%PB` | `P0000` onward, bit part hexadecimal | only "some input or output forced" | few channels, shared with panels | in the tree |
| LS XGI, XGR, XEC | 0054, bytes `%IB`, `%QB` | `%IX0.0.0` base, slot, point | same | same | in the tree; not compared with an example of the maker |
| Delta DVP | Modbus: X with 02 from 0400 hex, Y with 01 from 0500 hex | octal: `X20` is 0410 hex | not told | IP list | address list only; documented for ES2, EX2, SS2, SA2, SX2, SE |
| Delta AS, AH | Modbus, X and Y as bits | `X0.0` to `X63.15` | not told | | base for AS only reported: X from 6000 hex, Y from A000 hex (`docs/protokol/modbus-haritalari.md`); AH unclear. Do not light a lamp on this basis |
| M241, M251, M262 | Modbus: 01 = `%Q`, 02 = `%I` | `%IX0.0` | not told | extra connections may push out the panel | address list only |
| M221 | **not possible** | Modbus reaches only `%M` and `%MW` | | program must copy inputs to `%M` | user mapping |
| M340, M580, AC500, LS over Modbus, CODESYS | Modbus on user memory | as mapped by the user | not told | mapping in the program | user mapping |
| CompactLogix, ControlLogix | CIP Read Tag 4C | `Local:1:I.Data.3` | globally; see 4.2 | embedded I/O tag names differ by type | new, later |
| Micro800 | CIP Read Tag 4C | `_IO_EM_DI_00`, `_IO_EM_DO_00` | unclear | names reported, not confirmed | later |
| MicroLogix, SLC, PLC-5 | **leave out** | | | a wrong file type code puts a MicroLogix 1100 into a major fault | none |

Sources: first-generation S7-1200 from V4.5 is reported only (`docs/protokol/siemens-webapi.md`). Siemens [Web API, 11/2026](https://support.industry.siemens.com/cs/attachments/109977246/s71500_webserver_function_manual_en-US_en-US.pdf) p. 134, 208 to 216, [PUT/GET setting](https://cache.industry.siemens.com/dl/files/115/82212115/att_108330/v2/82212115_s7_communication_s7-1500_en.pdf) section 2.4, documented; [python-snap7](https://python-snap7.readthedocs.io/en/latest/plc-support.html) for R/H, documented by the project. Mitsubishi [SLMP](https://dl.mitsubishielectric.com/dl/fa/document/manual/plc/sh080956eng/sh080956engl.pdf), [FX5](https://dl.mitsubishielectric.com/dl/fa/document/manual/plcf/jy997d56001/jy997d56001k.pdf), documented. Omron [W342](https://files.omron.eu/downloads/latest/manual/en/w342_cs_cj_cp_nsj_communications_commands_reference_manual_en.pdf), documented; CP1L terminals [copy of the manual](https://www.manualslib.com/manual/346489/Omron-Cp1l.html?page=180), reported. FATEK [appendix 1](https://www.esea.cz/support/fatek/FBs_Manual/Manual_2/Appendix1.pdf), documented. LS [FEnet V2.21](https://www.ls-electric.com/upload/customer/download/dbc9c02d-a85b-4708-8fd7-400d81f040c7/User%20Manual_XGT%20FEnet_V2.21.pdf) chapter 8, documented. Delta DVP [programming manual](https://archive.org/download/manualsonline-id-dcc780e2-02d8-4d73-ad47-dca17d60a0c3/dcc780e2-02d8-4d73-ad47-dca17d60a0c3.pdf) (copy of the Delta manual) p. 4-11 for the addresses, sections 4.5.1 and 4.5.2: function 01 does not cover X, function 02 does; documented; AS [driver note](https://dl.weintek.com/public/PLC_Connect_Guide/DELTA_AS300_DVP_ES3_MODBUS_TCP_IP.pdf), device names only. Schneider [M221](https://download.se.com/doc/EIO0000003297/M221-Programming-Guide-EN-EIO0000003297-04.pdf) p. 136, [M241](https://jgautomatisatie.be/wp-content/uploads/2024/02/Schneider-Modicon_M241-Programming-Guide-EN-EIO0000003059-07.pdf), [M262](https://daxautomacao.com.br/wp-content/uploads/2020/09/M262-Guia-de-Programacao_compressed.pdf) p. 123, documented. Rockwell [PM004](https://literature.rockwellautomation.com/idc/groups/literature/documents/pm/1756-pm004_-en-p.pdf), reported (search extract; the file itself refused access). M340, M580, AC500, MicroLogix: see `docs/protokol`.

### 4.2 What the value is not

- **Image, not terminal.** Almost all protocols return the process image. It is refreshed once per cycle. A program can overwrite an input image.
- **STOP.** On M241 and M262 inputs freeze in STOP unless "Update IO while in stop" is chosen, and then `%Q` can still be changed over the network while the real outputs do not follow (documented, M241 guide p. 42, M262 guide p. 59). In STOP an output lamp is therefore no proof either. Whether others freeze was not collected. Show "controller is in STOP, values may be old" for every brand.
- **Outputs disabled.** FATEK can switch outputs off while the Y image stays unchanged (M1912, M1913). The LS status word tells whether inputs or outputs are forced. Read these flags with the pins and put them on the report.
- **Forced.** `None` means "not told", never "not forced". The interface must say so. For Logix, input tags are said to show the forced value and output tags the unforced one ([glossary](https://www.rockwellautomation.com/en-dk/docs/studio-5000-logix-designer/37-02/contents-ditamap/s5kd-glossary/f.html), reported). An output light on a Logix with forces could therefore be wrong.
- **Logix** updates I/O asynchronously at the configured packet interval; two bits read together need not be of the same moment (reported).
- **Terminal to address.** The library can only know factory defaults. Start addresses are changeable on Siemens; on Mitsubishi and LS they follow slot and parameters; on Omron racks the unit decides even the direction. So: default from the library, start address editable per device, and the note "check against the project".
- **Analog** values arrive as raw numbers. Without the range of the module no volts or milliamps can be stated. Show raw and let the user enter range and unit.

### 4.3 Load

- S7-1500: communication may take 50 % of the CPU by default; if it is fully used the cycle can become twice as long ([cycle times, 2014 edition](https://cache.industry.siemens.com/dl/files/558/59193558/att_112303/v1/s71500_cycle_and_reaction_times_function_manual_en-US_en-US.pdf) p. 19, documented). One small read per second is far below that, but it is not free.
- Mitsubishi answers SLMP in END processing, which lengthens the scan; one request per second, one connection (`docs/protokol/slmp.md`).
- LS XGB has three channels by default and shares them with panels (`docs/protokol/ls-xgt.md`). M221 takes eight clients; the ninth closes the oldest (`docs/protokol/modbus-haritalari.md`). **A live view must never take the last connection of the plant's own panel.** On refusal do not repeat faster; wait 30 s.
- Read whole words or bytes in one block and pick the bits, instead of single bits.
- Stop when the answer time doubles against the first ten reads, and say why (design).

### 4.4 Allow-list changes

Each line needs the test that everything next to it stays blocked.

| Protocol | Add | Must stay blocked |
|---|---|---|
| Siemens Web API | `PlcProgram.Browse` with type `tags`; `PlcProgram.Read` in mode `simple`, only for names that `Browse` returned with area I or Q; one JSON-RPC batch per interval | `PlcProgram.Write`, reading any other tag |
| SLMP | done in the tree: 0401 for X and Y | 1401, 1402, remote RUN and STOP |
| FINS | done in the tree: 0101 area F0 for CIO | 0102, 2301, 2302, 0401 |
| FATEK | done in the tree: 44 for X and Y, 1 to 256 points. To add: 43 with the same limits | 41 (RUN and STOP), 42 (single point control), 45, 47, 49 (write) |
| LS XGT | done in the tree: 0054 for `%PB`, or `%IB` and `%QB` | 0058; single-bit access because its address is ambiguous |
| Modbus | function 02 for M241, M251, M262 and DVP profiles; unit 255 for Schneider | 05, 06, 15, 16, 22, 23 |
| CIP | 4C for one user-named I/O tag | 4D, 4E, 53; one bit separates 4C from 4D |

## 5. Risks

1. **A green light is believed.** Somebody may touch a machine because the screen shows an output as off. Put "not a safety display" beside the pins and grey out old values.
2. **Pin reading on the Pi carries write ability** (group `gpio`). A stolen agent key must not lead there: fixed commands only, pin part separate from the network part.
3. **The vendor does not recommend `pinctrl` for production.** Its text format may change. Test the parser with recorded output of each chip type and fail with "unknown format", never with wrong pins.
4. **Remote loading can cut the branch it sits on:** wrong Wi-Fi settings, full disk, broken service. Return on the device itself, not from the server.
5. **Core dumps, flash images, `/etc` and Wi-Fi settings contain secrets.** Encrypt in the store, do not show in the file comparison.
6. **Simulators repeat our own assumptions.** Pi and ESP parts can reach `simulated` with recorded output and a fake device, never `field_verified`.

## 6. Order of work

1. Extend the pin model; adapt the six drivers; share one held connection per device.
2. PLC pins in the drawing for S7, SLMP, FINS, FATEK, LS and the Modbus M241 family. The editable start address exists already as device option `io`.
3. Raspberry Pi by SSH, read only: pins, health, level A backup. No cross-compiling needed, quickest way to a first real device.
4. Tasmota and ESPHome read only.
5. Siemens Web API tags, held points on FATEK.
6. Agent on ARM; own ESP template with OTA; then program loading with return.

## 7. Open questions

- `pinctrl` output on real 3B+, 4B and 5: fields, unusual pins, run time. The exact udev rule for `/dev/gpiomem*` on Debian 13 was not read.
- Does `ring` build for aarch64 musl with `cargo-zigbuild` on Windows?
- How should `HealthReport` treat devices without RUN or STOP?
- Siemens: does `PlcProgram.Read` return the process image and does it reflect forced values? The manual does not say.
- Logix: may I/O tags of embedded modules be read by 4C on current firmware, and are they structures? Micro800: names and access.
- Delta AS and AH: Modbus base addresses of X and Y from a Delta manual. Older DVP families and EH3, SV2: not covered by the manual that was read.
- FATEK: the note `docs/protokol/fatek-xgt.md` calls 43 unnecessary; for pins it is the only way to see held points. By the same note the M series has 43 and 44 in its binary protocol too.
- S7-1200 with firmware 4.7: forum users report PUT/GET refused although set ([thread](https://support.industry.siemens.com/forum/za/en/post/1198910), reported).
- Mender and SWUpdate on Pi 5; licence of libgpiod, PiShrink and Firmata.
- Does the user want to load programs to a Pi as files, as containers, or both?

## 8. Second reading

**Confirmed in the sources:** white paper statements on `pinctrl`, sysfs, pigpio, RPi.GPIO and `strict_gpiod`; `pinctrl` chooses between get and set without a keyword and does not write on `get`; registers mapped for reading and writing; `--` on RP1 when the input buffer is off; kernel line information without value; `get_throttled` bits, `EXT5V_V`, 80, 85 and 60 °C; no wear value in the kernel's SD/MMC list; ESPHome port, 15 minute restart, client limits, message numbers; Tasmota commands and retained messages; `gpio_get_level` returns 0 without input; Pico example (RP2350 only, 16.7 s, port 4242); SSH `restrict` and `command`; Rust target tiers; RAUC 1.15.2, Mender client 6.1, picotool 2.3.1; M221 functions 1 and 2 read `%M` only (edition 09/2025); M241 and M262 functions 1 and 2; FINS area F0, forced word first and value second, as the driver reads it; FATEK 43 and 44; Siemens `Browse` and `Read`; PUT/GET setting.

**Corrected or added:** state of the tree; `piTest` switches; `rpi-eeprom-update`; return with `tryboot`; ESPHome allow-list; TLS on Tasmota; S7-1500R/H versions; right for `Browse`; Delta DVP addresses; STOP on M262.

**Not read a second time:** S7 and SLMP refusal codes and device codes, LS manual, Rockwell and Micro800 rows, load figures of section 4.3, eMMC attributes, the 4.63 V threshold, core dump functions, Firmata, raspiBackup and the other backup tools, rpi-image-gen, SWUpdate, `cargo-zigbuild`, `ring`.

**No verdict possible without a device:** real `pinctrl` output, forced values over the Siemens Web API, I/O tags of Logix and Micro800, agent on ARM.
