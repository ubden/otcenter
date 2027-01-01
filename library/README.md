# Device library

One JSON file per manufacturer: `library/<vendor>.json`. The file is embedded into the
server and served to the UI. The Rust types in `crates/otc-core/src/library.rs` define the
format; `cargo test -p otc-server library` checks every file.

What each socket and terminal is for, its voltages and the fault codes stand apart, in
[`technical/`](../technical/README.md).

## Rules

1. **Never invent a value.** Leave a field out, or set `confirmed: false`, when no source backs it.
2. **Every number needs a source.** Add the data sheet or manual you read to the family's `sources`.
3. **`evidence` is `unverified` or `documented` here.** `simulated` is set when our simulator covers it,
   `field_verified` only by a completed field test form.
4. Turkish and English text both, in short plain sentences. No marketing language.
5. No logos, no copied pictures, no copied paragraphs from manuals.

## Ids

`vendor`, `vendor.family`, `vendor.family.model`: lower case, digits and dashes inside a part,
dots between parts. Example: `siemens.s7-1500.cpu-1516-3`. Ids never change after a release.

## Models

A model is one entry a user would pick from a list: a CPU or a panel with its own front.
Include every current CPU or panel size of the family whose width, ports or screen differ.
If a family has dozens of part numbers with the same front (only the output type differs),
add one model and name the variants in `note`. Typical: 3 to 10 models per family.

`name` is the type as the vendor writes it. Where it holds Turkish words, such as `7 inç panel`, `name_en` gives
the English name; `check.mjs` asks for it. The same goes for the name of a family.

`size` is the front view in millimetres (`width`, `height`, `depth`). For a rack system it is
the CPU module alone, without rack and power supply. A CPU that has all its sockets on the terminal base below it
(AC500) is measured with that base. Set `confirmed: true` only when you read
the number in a vendor document or on a distributor's product page, and name that source.

`ports[].kind`: `ethernet`, `fiber`, `rs232`, `rs485`, `rs422`, `usb_a`, `usb_b`, `usb_mini`,
`usb_micro`, `usb_c`, `sd`, `micro_sd`, `cf`, `can`, `profibus`, `mpi`, `expansion`, `audio`, `hdmi`.
`label` is the text printed next to the port, such as `X1 P1` or `COM1`.

## Inputs, outputs and pins

`io` lists the built-in inputs and outputs at their factory addresses, in the notation of the driver, such as
`[{ "start": "I0.0", "count": 14 }, { "start": "Q0.0", "count": 10 }]`. OTCenter reads exactly these when
somebody opens the live view. Leave it out when the project of the user decides the addresses.

`"failsafe": true` marks a controller that runs a safety program beside the normal one (F-CPU, SIL3 types). OTCenter
never writes to such a model, nor to a family of the class `safety_plc`; its note says who loads it.

`chip`, `memory` and `radio` describe a board (`microcontroller`, `single_board`). `pins` lists its headers:
one row per connector, every contact with its printed `name` and its `kind` (`signal`, `power`, `ground`,
`control`, `unused`). `address` is the name in a live report, such as `GPIO17`. `caution` marks contacts that
decide how the chip starts (`boot`), cannot drive anything (`input_only`) or belong to a part of the board
(`reserved`). `x` and `y` are the centre in millimetres from the upper left corner. A wrong pin can destroy
a board: take the order from the vendor's drawing, never from memory.

The `id` of a row is what the board prints beside the connector, such as `J8` or `RS485`, or plain English words where
nothing is printed, such as `inputs X01-X08`. The words stand as `rw_…` in `web/src/i18n`, so that the page can say
them in the language of the reader; a test finds words that are missing there.

## Drawing

`drawing.template` is the family id with the dots replaced by dashes, such as `siemens-s7-1500`.
`drawing.params` holds only what differs between the models of the family, such as
`{"leds": ["RUN/STOP", "ERROR", "MAINT"], "io": 24}`. Port, size and screen data already stand in
the model and must not be repeated.

## Drivers

`driver` names the way OTCenter monitors the family. Use one of:

| id | protocol | options |
|---|---|---|
| `s7` | S7 communication, TCP 102 | `rack`, `slot` |
| `siemens-web` | SIMATIC S7-1200/1500 Web API, HTTPS 443 | `tls_sha256` |
| `slmp` | MELSEC SLMP / MC protocol 3E, TCP | `port`: there is no usual one, the user enters it |
| `fins` | Omron FINS, UDP or TCP 9600 | `transport` (`udp`, `tcp`), `node` |
| `cip` | EtherNet/IP, TCP 44818 | `slot`, `change_value` |
| `umas` | Schneider UMAS over Modbus TCP 502 | |
| `modbus` | Modbus TCP, 502 | `unit` |
| `schneider-m2x1` | System words of M241, M251 and M262 over Modbus TCP 502 | `unit` |
| `schneider-m221` | System words of the M221 over Modbus TCP 502 | `unit` |
| `delta-dvp` | Registers of the DVP ES2, EX2, SS2, SA2, SX2 and SE over Modbus TCP 502 | `unit` |
| `weintek` | System registers of a panel whose project has a MODBUS Server, TCP 8000 or 502 | `unit` |
| `fatek-fbs` | FBs whose Ethernet board is set to Modbus/TCP, 502 | `unit` |
| `fatek` | FATEK communication protocol, TCP 500; the M series has no usual port | `series` (`fbs`, `b1`, `m`), `station` |
| `xgt` | LS XGT FEnet, TCP 2004 | `family` (`xgk`, `xgi`, `xgr`, `xgb`, `xec`) |
| `otc-node` | OTCenter node library on a board, over an MQTT broker, TCP 1883 | `device` |
| `tasmota-mqtt` | Tasmota over an MQTT broker, TCP 1883 | `device`, `full_topic` |
| `tasmota` | Tasmota over its web page, HTTP 80 | |
| `esphome` | ESPHome over its native interface, TCP 6053 | |
| `shelly` | Shelly of all generations, HTTP 80 | |
| `zigbee2mqtt` | A Zigbee2MQTT installation over its MQTT broker, TCP 1883 | `base_topic`, `backup` (`on` lets OTCenter ask for backups) |
| `zigbee-device` | One Zigbee device behind Zigbee2MQTT, over the same broker, TCP 1883 | `base_topic`, `device` |
| `raspberry` | Raspberry Pi and other Linux computers over SSH, TCP 22 | `host_key`, `folders` |
| `node-red` | Node-RED Admin API, HTTP 1880 | `root`, `tls`, `tls_sha256` |
| `schneider-ftp` | Stored application of M241, M251 and M262 over FTPS, TCP 21 | |
| `omron-ftp` | Backup that already lies on the SD card of an NJ or NX, over FTP, TCP 21 | |
| `hmi-ftp` | Alarm, history and recipe files of GOT2000, Weintek and DOP-100 over FTP; not the project | |
| `ping` | Only checks whether the device answers on the network; the usual choice for panels | |
| `tcp` | Only checks whether a TCP port is open | |

Leave `driver` out for a device without any network interface.

`other_drivers` lists further ways that need something which not every device has, such as a server in
the project of a panel. Each has a `driver`, its `driver_options` and `when`: what it takes and what
one gets for it. The device form offers them next to the usual one. Every family of ESP boards offers `esphome`,
`tasmota` and `tasmota-mqtt`: both programs are built for all of these chips
([Tasmota](https://ota.tasmota.com/tasmota32/), [ESPHome](https://esphome.io/components/esp32/), read on 2026-12-29).

## Screen

`screen` tells how the picture of a panel can be seen from outside: `method` is `vnc`, `web` (a page of
the panel), `vendor_tool` or `none`. `max_clients` is the number of connections the panel takes at the
same time; leave it out when no source gives it. `setup` lists ways to switch the function on, the
easiest first: on the `panel`, in the `project` (engineering software and download) or on a `computer`.
One action per step, menu names in the original wording, and the address of the document in `source`.
`password`, `licence` and `note` hold what else the user must know. OTCenter shows all of this when a
connection fails.

## Capabilities

One entry per function: `identify`, `health`, `io` (optional), `fingerprint`, `program_read`, `program_write`,
`image`, `screen`. `access` is `automatic` (OTCenter does it over the network), `bridge` (helper
on the engineering PC), `assisted` (step-by-step instructions, the file is picked up) or `none`.
`docs/arastirma/` holds what has been established; do not claim more than it does.
