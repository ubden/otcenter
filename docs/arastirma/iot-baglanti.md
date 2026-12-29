# Connection types for IoT devices

As of 2026-12-29. Nothing here was run, neither on hardware nor against a simulator. Status words: **documented** = read in a primary source; **reported** = secondary source or search extract only; **unclear** = not settled; **design** = our own proposal or inference, no source claims it.

Web pages were read through a tool that extracts answers from them. Check field names, topics and limits again in the linked source while coding.

Checked a second time by another reader on 2026-12-29, against the primary sources. Changed by that check: identity of devices at the `mqtt5` broker (section 2, **important**), Shelly switches, Tasmota certificates, features and Rust version of the client crate, licence question of `async-opcua`. Not checked again, among others: section 5 except the crates `async-opcua`, `snmp2`, `socketcan`, `tokio-modbus` and the pages on ESP-NOW, AWS, Azure; the Sparkplug text; NIST; the articles of Regulation 2024/2847 in the Official Journal.

## Recommendation

1. **MQTT first, OTCenter as a client.** One long-lived connection per broker, to a broker the factory already has or to our own. This alone reaches ESPHome, Tasmota, Shelly, Zigbee2MQTT, ChirpStack and Sparkplug devices.
2. **A built-in broker second, switched off by default.** It serves factories without a broker and carries the traffic between OTCenter and its own nodes: health, pins, load jobs. It must not carry production data between machines, because it stops whenever OTCenter stops or is updated.
3. **Crate for the built-in broker: `mqtt5` 0.56, behind our own module, marked experimental.** It is the only candidate with a per-topic authorisation hook, client certificates, `ring`, and a minimum Rust version below ours. It is also young: 16 security advisories in five weeks, one owner. **It does not tie a client certificate to one device** (section 2, notes): any device with a valid certificate can give itself the name of another one. So every device also needs its own password, or our own TLS front. For production recommend Mosquitto 2.1.4 as a separate service. `rumqttd` is out: no per-topic rights, old TLS.
4. **Crate for the client: `rumqttc-v4-next`, later `rumqttc-v5-next`.** Not from the same project as the broker, so that the two check each other in tests.
5. **Own nodes: MQTT 3.1.1 must be enough.** Put request id, reply address and expiry time into the message. MQTT 5 then only adds comfort.
6. **TLS with an own certificate authority for IoT, ECDSA P-256.** ESP32 gets a client certificate **and** an own random password; ESP8266 gets a pinned server and an own random password. With `mqtt5` the password proves which device it is, the certificate only opens the door.
7. **Port 1883 only as an exception** for devices that cannot do TLS, on one chosen network address, with a password and topic rights.
8. **Next after MQTT:** mDNS search on a button, HTTP for Shelly and Tasmota without a broker, OPC UA client, SNMP. **Not now:** CoAP, LwM2M, Matter, NATS, Kafka, ESP-NOW, CAN from the server.

## 1. What OTCenter needs from MQTT

| Need | MQTT 3.1.1 | MQTT 5 | Use in OTCenter |
|---|---|---|---|
| Birth and last will | yes | yes, plus a delay | online or offline |
| Retained message | yes | yes, plus expiry | last state is there at once after a restart |
| Request and reply | only by own agreement | Response Topic and Correlation Data | reading pins on demand, load jobs |
| Expiry of a message | no | yes | an old command must not run hours later |
| Reason codes | few | many | explain why a connection was refused |

Facts:

- The server publishes the will when the connection ends without a proper goodbye. It must close a connection that stays silent for 1.5 times the keep-alive time. MQTT 5 has a will delay, so that a short interruption raises no alarm; default 0. Documented: [MQTT 5.0](https://docs.oasis-open.org/mqtt/mqtt/v5.0/os/mqtt-v5.0-os.html).
- With a keep-alive of 30 s a dead device is noticed after at most about 45 s (design, from the rule above).

### Health rules (design)

1. **Online = birth message and a recent message.** "Online" is retained. If the broker itself dies, no will is sent and the old "online" stays. So the age of the last message always counts.
2. **Broker gone is one alarm, not 500.** When our own connection to the broker is lost, its devices become "unknown".
3. **Online is not healthy.** The will only tells that the network connection lives. Uptime, reset reason, free memory and signal come from the health message ([iot-pinler-saglik.md](iot-pinler-saglik.md), 3.2).
4. The arrival time at OTCenter is the time that counts; the clock of the device is extra information.
5. MQTT pushes, our `Driver` asks. The server holds one connection per broker and keeps the latest messages in memory; `health()` and `read_io()` read from there.

### QoS and retain (design)

| Message | QoS | Retained |
|---|---|---|
| status (birth, will) | 1 | yes |
| health | 1 | yes |
| pins, live | 0 | no |
| pins, full report | 1 | yes |
| command, load job | 1 | **never** |
| reply | 1 | no |

- No QoS 2. AWS IoT Core does not offer it, Azure IoT Hub closes the connection, RabbitMQ refuses or lowers it (documented, section 5 and 2).
- A retained command runs again at every reconnect. Tasmota names retained power messages as the main cause of "ghost switching" ([Tasmota](https://tasmota.github.io/docs/MQTT/), documented).

### Topics of our own node (design)

```
otc/v1/<device>/status        birth and will, retained
otc/v1/<device>/health        retained
otc/v1/<device>/pins          live or full report
otc/v1/<device>/reply/<id>    answer to one request
otc/v1/<device>/cmd/<name>    only OTCenter may publish here
```

A device may publish only below its own name and subscribe only to its own `cmd/#`. Every command carries `id`, `valid_until` and, for loading, the signature described in [iot-esp-derleme.md](iot-esp-derleme.md). The program file goes over HTTPS, not over MQTT.

### TLS limits of ESP8266 and ESP32

| Device and firmware | TLS abilities | Source |
|---|---|---|
| ESP8266, Arduino (BearSSL) | up to TLS 1.2; about 22 KB of buffers per connection plus a second stack of about 6 KB; the 16 KB receive buffer can shrink only if the server sends small records; checking against a CA needs the correct time | [documented](https://arduino-esp8266.readthedocs.io/en/latest/esp8266wifi/bearssl-client-secure-class.html) |
| ESP8266, Tasmota | not in the ready-made firmware, needs an own build; then about 7.0 to 7.4 KB in operation and 6.5 to 8.4 KB more during the handshake; 0.3 to 1.8 s per connection; server key RSA up to 2048 bits; **ECDSA P-256 or P-384 only if built with `USE_MQTT_TLS_ECDSA`**; buffers of 1024 bytes, so the server must not send larger records | [TLS](https://tasmota.github.io/docs/TLS/), [MQTT](https://tasmota.github.io/docs/MQTT/), documented |
| ESP8266, ESPHome | only one SHA-1 fingerprint of the server certificate; must be changed in the device when the certificate is renewed | [documented](https://esphome.io/components/mqtt/) |
| ESP32, ESPHome | own CA, client certificate and key | same page, documented |
| ESP32, Tasmota | TLS in the ready-made firmware | documented, as above |
| ESP32, ESP-IDF | client certificate, key in a protected peripheral or secure element, session tickets, TLS 1.3 | [ESP-TLS](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/protocols/esp_tls.html), documented |
| ESP32, MQTT library | MQTT 5; since ESP-IDF 6.0 a separate component `espressif/mqtt` | [documented](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/protocols/mqtt.html) |

Consequences for the server side (design):

- Certificates ECDSA P-256, chain as short as possible, TLS 1.2 stays allowed next to 1.3. An ESP8266 with Tasmota reaches such a server only with an own build that sets `USE_MQTT_TLS_ECDSA` (table above).
- **`rustls` does not negotiate the record size.** The request for it was closed in 2021 with the advice to configure both ends instead ([issue 585](https://github.com/rustls/rustls/issues/585), documented). It can cap what it sends with [`max_fragment_size`](https://docs.rs/rustls/latest/rustls/server/struct.ServerConfig.html) (documented). `mqtt5` does not set this value and takes no ready-made TLS configuration ([source](https://docs.rs/mqtt5/latest/src/mqtt5/broker/tls_acceptor.rs.html), documented). So with our own broker an ESP8266 must keep the 16 KB buffer, until that is changed upstream. Whether enough memory is left beside a real sketch is **unclear**; only a board can tell.

## 2. Broker inside OTCenter or broker of the factory

| | Built-in | Existing broker |
|---|---|---|
| Installation | none, one file | second program, its own rights and certificates |
| Joining a device | OTCenter issues certificate and rights in one step | the administrator of the broker does it, or a script |
| When OTCenter stops | all connections drop | devices keep talking to each other |
| Maturity | low | high (Mosquitto) |
| Verdict | for our own nodes and small plants | for everything that production depends on |

### Candidates

| Broker | Version and date | Licence | Rights per topic | Client certificates | Known holes, state | Verdict |
|---|---|---|---|---|---|---|
| **`mqtt5`** (Rust) | [0.56.0, 2026-12-14](https://crates.io/api/v1/crates/mqtt5) | MIT or Apache-2.0 | yes, own code through [`AuthProvider`](https://docs.rs/mqtt5/latest/mqtt5/broker/auth/trait.AuthProvider.html) | [checked against the authority](https://docs.rs/mqtt5/latest/mqtt5/broker/config/struct.TlsConfig.html), but **not tied to the client id** (notes below), no revocation list | [16 advisories](https://github.com/LabOverWire/mqtt-lib/security/advisories) from 9 Nov to 14 Dec 2026; [one owner](https://crates.io/api/v1/crates/mqtt5/owners) | **built-in, experimental** |
| **RMQTT** (Rust) | [0.24.0, 2026-09-19](https://crates.io/api/v1/crates/rmqtt) | MIT or Apache-2.0 | [yes](https://raw.githubusercontent.com/rmqtt/rmqtt/master/README.md) | [yes](https://docs.rs/rmqtt-net/latest/rmqtt_net/struct.Builder.html), can take the user name from the certificate (`cert_cn_as_username`) | [no advisory published](https://github.com/rmqtt/rmqtt/security/advisories), which proves nothing; needs Rust 1.94, the next version [1.95](https://raw.githubusercontent.com/rmqtt/rmqtt/master/Cargo.toml) | **second choice** |
| **`rumqttd`** (Rust) | [0.20.0, 2025-09-29](https://crates.io/api/v1/crates/rumqttd) | Apache-2.0 | [no](https://raw.githubusercontent.com/bytebeamio/rumqtt/main/rumqttd/src/lib.rs); the login hook sees no topic | behind a [build option](https://raw.githubusercontent.com/bytebeamio/rumqtt/main/rumqttd/Cargo.toml) | `tokio-rustls` 0.25 and `rustls-webpki` 0.102; [keeps running after its router died](https://github.com/bytebeamio/rumqtt/issues) (issue 1077) | **no** |
| **`ntex-mqtt`** (Rust) | [10.0.2, 2026-11-16](https://crates.io/api/v1/crates/ntex-mqtt) | MIT or Apache-2.0 | write it yourself | write it yourself | a framework, not a broker | no |
| **Mosquitto** | [2.1.4, 2026-11-17](https://mosquitto.org/ChangeLog.txt) | [EPL-2.0 or BSD-3-Clause](https://raw.githubusercontent.com/eclipse-mosquitto/mosquitto/master/LICENSE.txt) | yes, also with name patterns | yes, name from the certificate and revocation list ([`use_identity_as_username`, `crlfile`](https://mosquitto.org/man/mosquitto-conf-5.html)) | 2.1.3 closed a memory error in the built-in WebSocket code that could allow code execution; use 2.1.4 or newer | **recommended external broker** |
| **NanoMQ** | [0.25.7, October 2026](https://github.com/nanomq/nanomq/releases) | [MIT](https://github.com/nanomq/nanomq) | not checked | not checked | marked "Latest" and "first beta" at once; fixes for memory errors | works as a client target, no recommendation |
| **EMQX** | 5.9 and later | [BSL 1.1](https://raw.githubusercontent.com/emqx/emqx/master/LICENSE) | yes | yes | production use allowed on a single node, not as an embedded or hosted service; Apache-2.0 after four years | connect to it, **never ship it** |

All cells without a further word are documented at the linked page, except the abilities of EMQX, which were not looked up.

Notes:

- **`mqtt5` rights had real gaps.** Until 0.49.0 a client allowed to read `a/+` could subscribe to `a/#` and read everything below ([GHSA-4jjc-mgf6-rgp9](https://github.com/LabOverWire/mqtt-lib/security/advisories/GHSA-4jjc-mgf6-rgp9), documented). Use 0.56 or newer. Do not use its rule files: write our own provider that compares fixed prefixes and refuses every wildcard except the last `#` below the device's own name.
- **Its defaults are open:** port 1883 on all addresses, 256 MB packets, and by its own tests anonymous access allowed ([configuration](https://docs.rs/mqtt5/latest/src/mqtt5/broker/config/mod.rs.html), documented). Set every value ourselves and test that an anonymous client is refused.
- **Never use its configuration file or reload.** Up to 0.54.0 a reload replaced a provider set by the program with one from the file, and anonymous clients got in ([GHSA-mrp7-gr4v-2wqf](https://github.com/LabOverWire/mqtt-lib/security/advisories/GHSA-mrp7-gr4v-2wqf), documented; fixed in 0.54.1).
- Leave out its features for QUIC and WebSocket. **Both are on by default**, so write `default-features = false, features = ["broker"]` ([Cargo.toml](https://raw.githubusercontent.com/LabOverWire/mqtt-lib/main/crates/mqtt5/Cargo.toml), documented). `quinn-proto` alone has [eight advisories since October 2026](https://rustsec.org/advisories/) (documented).
- The interface changes with almost every release ([change log](https://raw.githubusercontent.com/LabOverWire/mqtt-lib/main/CHANGELOG.md), documented). Pin the exact version, hide it behind one module.
- **A client certificate does not prove which device it is.** An earlier version of this note said the crate ties identity to the certificate. The 0.56.0 source shows otherwise (documented):
  - `CertificateAuthProvider` reads the fingerprint from the client id (`cert:` plus 64 hex digits), that is, from what the device writes about itself, and it allows every topic ([providers.rs](https://docs.rs/mqtt5/latest/src/mqtt5/broker/auth/providers.rs.html)).
  - The broker refuses such an id only if the connection has **no** verified certificate. It does not compare the fingerprint with the certificate that was presented ([connect.rs](https://docs.rs/mqtt5/latest/src/mqtt5/broker/client_handler/connect.rs.html), lines 265 to 275; [transport.rs](https://docs.rs/mqtt5/latest/src/mqtt5/broker/transport.rs.html)). Its own [guide](https://raw.githubusercontent.com/LabOverWire/mqtt-lib/main/AUTHENTICATION.md) reads as if it did.
  - Our own `AuthProvider` cannot repair this: it gets the CONNECT message and the address, never the certificate.
  - Result: one stolen node with a valid certificate can log in as every other node. A fingerprint is no secret.
- **Ways out (design).** (a) *Now:* besides the certificate every device has an own random password of 128 bits; our provider checks name and password together and binds the topics to that name. (b) *Later:* our own TLS front with `tokio-rustls`, already in the tree: it reads the certificate, compares it with the client id, and hands the stream to the broker on 127.0.0.1. This also lets us set `max_fragment_size` for the ESP8266, but the broker then sees only the address of our front. (c) RMQTT or Mosquitto, which take the name from the certificate. (d) A change in `mqtt5` itself; report the gap to the maintainer in private, as its [policy](https://raw.githubusercontent.com/LabOverWire/mqtt-lib/main/SECURITY.md) asks.
- A lost device is locked out by deleting its password from our table and calling [`disconnect_client`](https://docs.rs/mqtt5/latest/mqtt5/broker/router/struct.MessageRouter.html); its exact behaviour is not described there. Deleting only the certificate entry is not enough.
- **RabbitMQ as factory broker is a trap:** wildcard subscriptions get no retained messages ([documented](https://www.rabbitmq.com/docs/mqtt)). Birth messages and announcements stay invisible until the device sends again. Detect it and tell the user.
- Mosquitto on Windows: up to 8192 connections since 2.1.0, before that 2048 ([documented](https://mosquitto.org/ChangeLog.txt)).

### Licences and AGPL-3.0

MIT, Apache-2.0 and BSD parts can go into our program. Apache-2.0 is on the FSF list of licences compatible with GPLv3 ([FSF](https://gplv3.fsf.org/wiki/index.php/Compatible_licenses), reported). Do not link the `paho-mqtt` crate: it is [EPL-2.0](https://crates.io/api/v1/crates/paho-mqtt) (documented), which fits only if its authors named a secondary licence (reported). `async-opcua` is MPL-2.0. That fits: [section 1.12 of the MPL](https://www.mozilla.org/en-US/MPL/2.0/) names AGPL-3.0 as a "Secondary License", and section 3.3 allows the combination, unless the authors marked their files "Incompatible With Secondary Licenses" (documented). Look for that mark before adding the crate; its files keep the MPL. Talking to a broker over the network brings no licence duty.

### 500 devices (design, must be measured)

| Load | Estimate |
|---|---|
| Health once a minute | about 8 messages per second |
| All 500 stream pins at the allowed 5 per second | 2,500 messages per second; does not happen, pins stream only while somebody looks |
| All reconnect after a restart | 500 TLS handshakes at once |

- RMQTT publishes about 150,000 messages per second on one server machine ([README](https://raw.githubusercontent.com/rmqtt/rmqtt/master/README.md), documented as the maker's own figure). Our load is far below that.
- One x86-64 core makes about 2,357 full handshakes per second with `rustls` 0.23.37 and the faster `aws-lc-rs` ([InfoQ](https://www.infoq.com/news/2026/09/rustls-one-decade/), reported from a search extract). We use `ring` on slower computers; even a tenth of that is a few seconds.
- **The real limit is a setting:** `mqtt5` accepts only a quarter of `max_clients` as connections that have not logged in yet. Set `max_pending_connections` ourselves, and let nodes wait a random 0 to 30 s before they reconnect.
- Memory per TLS connection was not found for any of the Rust brokers. Measure it.
- Do not write every message to SQLite. Keep the last value in memory, store changes of state and one health record per interval.

## 3. The client crate

| Crate | State | Verdict |
|---|---|---|
| [`rumqttc`](https://crates.io/api/v1/crates/rumqttc) 0.25.1 | 2025-11-21, 3.3 million downloads in the last period, [last commit 2026-05-01](https://github.com/bytebeamio/rumqtt/commits/main/). Pins `rustls-webpki` 0.102.8 with [four open advisories](https://github.com/bytebeamio/rumqtt/issues/1067), no answer from the maintainers | no |
| [`rumqttc-next`](https://crates.io/api/v1/crates/rumqttc-next) 0.35.0 | 2026-12-19, fork since February 2026, separate packages for [3.1.1](https://docs.rs/crate/rumqttc-v4-next/latest) and 5, `rustls-webpki` 0.103, Rust 1.88 according to crates.io, Apache-2.0. `aws-lc-rs` is the default; we need `default-features = false, features = ["use-rustls-ring"]` ([features](https://crates.io/api/v1/crates/rumqttc-v4-next)). 0.35.1-alpha of 2026-12-24 is a test version: pin `=0.35.0` | **yes** |
| `mqtt5`, client part | [speaks 3.1.1 and 5](https://docs.rs/mqtt5/latest/mqtt5/types/struct.ConnectOptions.html) | reserve |

All documented. In the file we read, `rumqttc` uses the old `rustls-webpki` only for an error type ([tls.rs](https://raw.githubusercontent.com/bytebeamio/rumqtt/main/rumqttc/src/tls.rs)); the holes are probably not reachable, but every audit reports them. The fork has one main author under a pseudonym; read its changes before each update.

Our tree is not affected by the newest findings: `Cargo.lock` has `rustls` 0.23.49 and `rustls-webpki` 0.103.17; fixed since [0.23.46](https://rustsec.org/advisories/RUSTSEC-2026-0349) and [0.103.16](https://rustsec.org/advisories/RUSTSEC-2026-0382) (documented).

## 4. Conventions on top of MQTT

| Convention | State | Who speaks it | Recommendation |
|---|---|---|---|
| Home Assistant discovery | living documentation | ESPHome (with `mqtt:` in its YAML), Zigbee2MQTT, OpenMQTTGateway | **now**, read only |
| Tasmota own topics | current | Tasmota | **now** |
| Shelly own topics | current | Shelly Gen1, Gen2 and later | **now** |
| Sparkplug B | 3.0.0 of 2022, also ISO/IEC 20237:2023 | industrial gateways and SCADA | **later**, first as listener |
| Homie | 5.0.0 of 2025-05-11 | hobby devices | later, small |

**Correction to a common belief:** Tasmota and Shelly do not announce themselves by Home Assistant discovery. Tasmota has [removed it from all builds](https://tasmota.github.io/docs/Home-Assistant/) (documented; the same page still carries older instructions). For Shelly only community scripts were found (reported).

### Home Assistant discovery

Facts, documented on [the MQTT page](https://www.home-assistant.io/integrations/mqtt/) and [the sensor page](https://www.home-assistant.io/integrations/sensor.mqtt/):

- Topic `<prefix>/<component>/[<node_id>/]<object_id>/config`, prefix `homeassistant` by default. One message per value, or one message for a whole device (component `device`).
- The device block gives identifiers, connections, name, maker, model and software version. Key names may be shortened (`stat_t`, `cmd_t`, `dev`, `ids`, `mf`, `mdl`, `sw`). An empty retained message removes the entry.
- Values: `state_topic`, `unit_of_measurement`, `device_class`, `expire_after`, availability topics with `online` and `offline`. `value_template` is a Jinja template.
- Home Assistant publishes `online` to `homeassistant/status` and devices then announce themselves again.

How to use it (design):

1. The user presses "search on this broker". OTCenter subscribes for 30 s to the list below, shows what it found, and the user picks. Nothing is added by itself.
2. Group by identifiers. Take maker, model and version as **claims of the device**, evidence `unverified`.
3. Show the values with name, unit and age. For templates, understand the plain form `{{ value_json.a.b }}` first; otherwise show the raw value and say so. [`minijinja`](https://crates.io/api/v1/crates/minijinja) 3.1.0 (Apache-2.0) could evaluate more; these templates come from strangers, so limit time and memory.
4. Ignore `command_topic` completely. Never publish to `homeassistant/status`; it would wake every device in the plant.

| Search subscription | Finds |
|---|---|
| `homeassistant/+/+/config`, `homeassistant/+/+/+/config` | announced devices |
| `tasmota/discovery/+/config` | Tasmota: address, name, MAC, module, version, topics ([source](https://raw.githubusercontent.com/arendst/Tasmota/development/tasmota/tasmota_xdrv_driver/xdrv_12_discovery.ino), documented, retained) |
| `shellies/announce`, `shellies/+/online` | Shelly Gen1 ([documented](https://shelly-api-docs.shelly.cloud/gen1/#mqtt-support)) |
| `+/online` | Shelly Gen2 and later with default prefix ([documented](https://shelly-api-docs.shelly.cloud/gen2/ComponentsAndServices/Mqtt)); other devices may match too |
| `zigbee2mqtt/bridge/state`, `zigbee2mqtt/bridge/devices` | Zigbee2MQTT and its devices ([documented](https://www.zigbee2mqtt.io/guide/usage/mqtt_topics_and_messages.html), retained) |
| `spBv1.0/#` | Sparkplug |
| `homie/5/+/$state` | Homie ([documented](https://homieiot.github.io/specification/)) |

Never subscribe to `#`.

### Tasmota and Shelly

| | Online sign | Values | What we may send |
|---|---|---|---|
| Tasmota | `tele/<topic>/LWT`: `Online`, `Offline` | `tele/<topic>/SENSOR`, every 300 s by default; `stat/<topic>/...` | the fixed list in [iot-pinler-saglik.md](iot-pinler-saglik.md) (`Status 0` to `13`, `State`, `GPIO`, `GPIORead`; `GPIO 255` only on certain versions) |
| Shelly Gen2 and later | `<id>/online`: `true`, `false` | `<id>/events/rpc`; `<id>/status/<part>` only if switched on | calls on `<id>/rpc` with names that only read; take the list from the Shelly documentation method by method |
| Shelly Gen1 | `shellies/<model>-<id>/online` | `shellies/<model>-<id>/...` | nothing |

- Shelly Gen2 and later supports an own CA and client certificates; **Gen1 has no TLS for MQTT** (documented, both links above).
- On Shelly Gen2 the switch `enable_control` is **on by default** (documented). Anyone who can publish on the broker can then switch the relay. Report this as a finding.
- **Turning `enable_control` off is not enough.** It covers only the `command` topics. The calls on `<id>/rpc` have their own switch, `enable_rpc`, which is `true` in the example of the documentation (documented; that a relay still switches through `rpc` then is our conclusion). Our own reading needs `rpc`, so the real lock is the rights table of the broker. Report both switches.
- `ssl_ca` set to `*` means TLS **without** checking the server (documented). Report it too.

### Sparkplug B

Read in the [3.0.0 text](https://sparkplug.eclipse.org/specification/version/3.0/documents/sparkplug-specification-3.0.0.pdf), all documented:

- Topics `spBv1.0/<group>/<type>/<edge node>[/<device>]`. NBIRTH and DBIRTH list every metric with name and type; NDATA and DDATA carry changes; NDEATH is the will of the edge node, QoS 1, not retained, with the counter `bdSeq` that ties it to its birth.
- After an NDEATH all metrics of that node and its devices are stale.
- A host application must publish a retained `STATE` message on `spBv1.0/STATE/<host id>`. Edge nodes can be set to wait for one particular host.
- Births are not retained. Who connects later sees numbers without names until the next birth. The way out is a "rebirth" command, or a broker that stores births. Mosquitto has a plugin for this since [2.1.0](https://mosquitto.org/ChangeLog.txt).

Version 4.0 was announced for 2024 or 2025 (reported); no release was found on the [specification page](https://sparkplug.eclipse.org/specification/), which lists 3.0 as the newest. ISO/IEC 20237:2023 is the same text (reported).

**Plan (design):** a passive listener that shows groups, nodes, devices and metrics. It publishes neither `STATE` nor rebirth, so it is **not** a conforming host application; say so. Rebirth is a command to a foreign device: only by hand, with permit. Never NCMD or DCMD otherwise.

**Crates:** [`srad`](https://crates.io/api/v1/crates/srad) 0.7.0, 2026-11-13, MIT or Apache-2.0, active, few users. [`lb-sparkplugb-rs`](https://crates.io/api/v1/crates/lb-sparkplugb-rs) 0.1.1, 10 downloads, no repository named: no. For listening only, the message format alone is enough; look at `srad` as a source of test data in `otc-sim`.

## 5. Other connection types

Effort: **S** = existing crate, one driver and a simulator part. **M** = several parts, own data model or interface. **L** = own subsystem. "Who uses it" is general knowledge, not looked up, unless linked.

| Type | Who uses it | Value for a factory | Rust crate, licence, state | Effort | When |
|---|---|---|---|---|---|
| **HTTP/REST, webhooks** | Shelly, Tasmota, Raspberry programs, small gateways | high; works without a broker | `reqwest`, `axum`, already in the tree | S | **now** |
| **OPC UA client** | newer PLCs, SCADA, machine makers | high; names and types come with the values | [`async-opcua`](https://crates.io/api/v1/crates/async-opcua) 0.20.1, 2026-12-21, MPL-2.0; supports [only the newest stable Rust](https://github.com/FreeOpcUa/async-opcua) | M | **next** |
| **SNMP** | switches, UPS, printers, access points | high for the network around the machines | [`snmp2`](https://crates.io/api/v1/crates/snmp2) 0.5.3, 2026-11-02, MIT or Apache-2.0, v1 to v3 | S | **next**; v3 first, only GET |
| **Modbus RTU through a gateway** | meters, drives, sensors | high | `tokio-modbus` 0.17, in the tree. Gateway speaking Modbus TCP: works by unit number. Raw RTU over TCP: `attach_slave` takes [any async stream](https://docs.rs/tokio-modbus/latest/tokio_modbus/client/rtu/fn.attach_slave.html) | S | **now** for Modbus TCP gateways, raw RTU next |
| **Zigbee through Zigbee2MQTT** | sensors, meters, switches | medium | none needed; [2.14.4](https://github.com/Koenkk/zigbee2mqtt/releases), arrives by MQTT | S | **now**, with section 4 |
| **BLE through an ESP** | temperature and beacon sensors | medium | none needed; [OpenMQTTGateway](https://docs.openmqttgateway.com/) translates to MQTT with Home Assistant discovery | S | **now**, with section 4. No Bluetooth in the server |
| **LoRaWAN through ChirpStack** | meters and sensors over long distances | medium | none needed; ChirpStack is [MIT](https://github.com/chirpstack/chirpstack), JSON by MQTT on [`application/<id>/device/<eui>/event/...`](https://www.chirpstack.io/docs/chirpstack/integrations/mqtt.html); the [`status` event](https://www.chirpstack.io/docs/chirpstack/integrations/events.html) carries battery and margin | S | later. Sensors report rarely: "offline" needs a limit per device |
| **WebSocket** | brokers behind a firewall, own programs | low by itself | `tokio-tungstenite`, already in the tree | S | only as a path for MQTT, later |
| **CAN** | drives, vehicles, CANopen machines | medium | [`socketcan`](https://crates.io/api/v1/crates/socketcan) 4.0.0, 2026-09-05, MIT, Linux only | M | later, in the agent on a Raspberry Pi, listening only |
| **Cloud as target** (AWS IoT, Azure IoT) | company reporting | low for this tool; an open door to the outside | our MQTT client | M | later, off by default, sending only |
| **CoAP** | battery sensors on radio networks | low | [`coap`](https://crates.io/api/v1/crates/coap) 0.29.0, 2026-10-07, MIT; [`coap-lite`](https://crates.io/api/v1/crates/coap-lite) 0.13.3 | S | no |
| **LwM2M** | mobile radio sensors | low | [`lwm2m`](https://crates.io/api/v1/crates?q=lwm2m&per_page=20) 0.1.0, four days old | L | no |
| **Matter, Thread** | building technology | low | [`rs-matter`](https://github.com/project-chip/rs-matter), Apache-2.0, no stable interface yet, not certified | L | no; look again in a year |
| **ESP-NOW** | ESP among themselves | low | none; needs an ESP as gateway | M | no driver. If used: 250 or 1470 bytes per message, at most 17 encrypted partners, [broadcast cannot be encrypted](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/network/esp_now.html) |
| **NATS** | software systems | low | [`async-nats`](https://crates.io/api/v1/crates/async-nats) 0.53.0, Apache-2.0 | S | no; its server speaks [MQTT 3.1.1](https://docs.nats.io/running-a-nats-service/configuration/mqtt), our client reaches it |
| **Kafka** | company IT | low here | [`rdkafka` 0.40, `rskafka` 0.6 of March 2025, `krafka` 0.43](https://crates.io/api/v1/crates?q=kafka&sort=recent-downloads&per_page=20) | M | no; a bridge in the IT department does this better |

Versions, dates and licences documented at the links.

Clouds, documented: [AWS IoT Core](https://docs.aws.amazon.com/iot/latest/developerguide/mqtt.html) speaks 3.1.1 and 5, QoS 0 and 1. [Azure IoT Hub](https://learn.microsoft.com/en-us/azure/iot/iot-mqtt-connect-to-iot-hub) speaks 3.1.1 over TLS with fixed topics, MQTT 5 as preview; it does not keep retained messages.

OPC UA: use only signed and encrypted connections with a certificate that a person has accepted; read, browse and subscribe, no write and no method call. `rust-version` in our workspace is 1.91; `async-opcua` may force it upwards.

## 6. Finding devices by mDNS

Started by hand only, runs for a few seconds, shows a list, adds nothing by itself.

| Service | Device | Useful fields |
|---|---|---|
| `_esphomelib._tcp` | ESPHome with its native interface | version, mac, board, platform, network, config_hash, whether encryption is set ([source](https://raw.githubusercontent.com/esphome/esphome/dev/esphome/components/mdns/mdns_component.cpp)) |
| `_arduino._tcp` | Arduino programs with network loading | board; `auth_upload` = `no` means **anyone can load a program**: report it ([source](https://raw.githubusercontent.com/espressif/arduino-esp32/master/libraries/ESPmDNS/src/ESPmDNS.cpp)) |
| `_shelly._tcp` | Shelly Gen2 and later | `gen` ([Shelly](https://shelly-api-docs.shelly.cloud/gen2/General/mDNS)) |
| `_http._tcp` | Shelly of all generations, ESPHome with web server, many others | ask only `/`, no guessing of addresses |

All documented.

- **Crate:** [`mdns-sd`](https://crates.io/api/v1/crates/mdns-sd) 0.23.1, 2026-12-18, MIT or Apache-2.0, Rust 1.71 (documented).
- mDNS does not cross routers or VLAN borders. If the IoT devices are in their own network, as recommended below, the server finds nothing. Then search on the broker (section 4), or let `otc-bridge` on a computer in that network search and report (design).
- ESPHome can switch mDNS off ([documented](https://esphome.io/components/mdns/)). An empty list does not mean "no devices".
- Everything in these records is typed in by the sender. Show it as text, never use it as proof of identity.
- Shelly and `_http._tcp` answers only lead to HTTP reading; no factory network is scanned address by address.

## 7. Security

### Why open port 1883 is a risk in a plant

- **Nothing is encrypted, also not the password.** Shadowserver warns that even instances with a password leak data on 1883 ([documented](https://www.shadowserver.org/what-we-do/network-reporting/open-mqtt-report/)).
- **Without rights per topic, one device is all devices.** Any sensor could publish a switching command for a relay or read every value. This is a consequence of how MQTT works.
- **It is common.** In January 2026 Censys counted over 650,000 reachable MQTT hosts; more than 480,000 let anyone connect ([documented](https://censys.com/blog/unauth-mqueue-problem)).
- **Attackers use MQTT themselves.** The IOCONTROL malware for PLCs, panels, cameras and routers takes its orders over MQTT with TLS on 8883 ([Claroty](https://claroty.com/team82/research/inside-a-new-ot-iot-cyber-weapon-iocontrol), documented). So IoT devices must not reach the internet, on any port.

Exception listener (design): some devices have no choice, such as Shelly Gen1 and ready-made Tasmota on ESP8266. For them: off by default, bound to one chosen address, own user per device, rights only for its own topics, shown permanently as a warning. Load jobs and secrets never go over it.

### How a new device joins (design)

The pattern exists already: the pairing code of `otc-bridge` holds address, certificate fingerprint and key in one line.

1. The user creates the device in OTCenter and gets a **join key**: 128 random bits, one use, valid for example 30 minutes, tied to this one device. The server stores only its hash.
2. The key reaches the device together with the server address and the fingerprint of our IoT authority:
   - by USB at the first load, written to its settings area, not into the program; or
   - by phone: Espressif's provisioning offers encrypted transfer with proof of possession (security 1 or 2) and own fields over Bluetooth or an own Wi-Fi network ([documented](https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/provisioning/provisioning.html)). Never security 0.
3. The device makes its own P-256 key. The private key never leaves it.
4. It sends join key and certificate request over HTTPS and accepts only the server with the pinned fingerprint.
5. OTCenter checks the key, ignores every name in the request, and issues a certificate with the device id it knows, for client login only. The same answer carries the own random password of the device; the server stores only its hash. It is needed as long as the broker does not compare certificate and name (section 2).
6. The device logs in to the broker. OTCenter shows it as "joined", with MAC, chip and program fingerprint, and a person confirms.
7. Renewal at two thirds of the lifetime with a new request over the working connection. Azure does the same over MQTT ([documented](https://learn.microsoft.com/en-us/azure/iot/iot-mqtt-connect-to-iot-hub)); EST is the standard for it over HTTPS ([RFC 7030](https://www.rfc-editor.org/rfc/rfc7030), documented). Our own small call is enough; EST would add formats nobody here needs.

Tools: `rcgen` 0.14.12, already in the tree, [reads and checks a request and signs the certificate](https://docs.rs/rcgen/latest/rcgen/struct.CertificateSigningRequestParams.html) with its `x509-parser` feature (documented).

Points that go wrong easily:

- **Separate authority.** The certificate of the web interface is self-made and pinned by the bridge. IoT needs an own authority, so that the server certificate can be renewed without touching 500 devices.
- **The authority key is the most valuable secret.** Keep it in the password store, include it in the backup of OTCenter, and test the restore. If it is lost, every device must join again.
- **Time.** Certificates need a clock, and a plant without internet may have no time server. The join answer should carry the time; name a local time server in the settings. An ESP32 without time must not accept an expired certificate silently; it should report the state.
- **ESP8266:** pinned server key and an own random password per device, no client certificate by default because of memory and time.
- **Limits:** five wrong join keys per address, then a pause; every try goes into the log.
- **Locking out** means deleting the password of the device from our table and ending its session. Its certificate stays valid until it expires, because `mqtt5` reads no revocation list (documented, link in section 1). Keep the lifetime short, for example 90 days. With an external broker its administrator must lock the device out there as well.

### Network

- Own network segment for IoT, separate from the PLC network. NIST's example for PLC plants with IIoT shows **separate segments** for these parts and leads their traffic through the firewall of the DMZ ([SP 800-82r3](https://nvlpubs.nist.gov/nistpubs/SpecialPublications/NIST.SP.800-82r3.pdf), 5.4.2, documented).
- Rules to print for the user (design): IoT to OTCenter on 8883 and on the HTTPS port; OTCenter to IoT only for the chosen ways (HTTP, 6053, 3232, 8266); IoT to PLC nothing; IoT to internet nothing; devices among themselves nothing.
- OTCenter has a foot in both networks. It must never pass traffic from one to the other.

### Rules inside OTCenter

- The MQTT driver gets an **allow-list for publishing**. Only the fixed Tasmota and Shelly questions and `otc/v1/<device>/cmd/` for reading pins are on it. The test: everything else gives `Blocked`, including `cmnd/x/POWER`, Sparkplug NCMD and DCMD, `homeassistant/...` and any retained message.
- Loading and switching go through `Writer` with a `MaintenancePermit`.
- For a factory broker ask for a user that may only read, plus the few question topics. Then the broker blocks us even if our code is wrong.
- Payloads come from strangers: limit size, depth and number of topics per broker; store unknown topics as counts only.

### Law, as far as it touches this tool

This is a reading of the texts, not legal advice.

| Date | What applies |
|---|---|
| 2025-08-01 | Cyber security rules of the Radio Equipment Directive for devices with radio and internet connection (Regulation 2022/30) |
| 2026-06-11 | Cyber Resilience Act: rules on testing bodies |
| 2026-09-11 | Cyber Resilience Act, Article 14: report actively exploited holes and severe incidents. Also for products sold earlier (Article 69) |
| 2027-12-11 | Cyber Resilience Act in full; Regulation 2022/30 ends the same day |

Documented: [Regulation 2024/2847](https://eur-lex.europa.eu/eli/reg/2024/2847/oj/eng), Articles 69 and 71, read in the [Spanish edition of the Official Journal](https://www.boe.es/doue/2024/2847/L00001-00081.pdf); [Commission page](https://digital-strategy.ec.europa.eu/en/policies/cyber-resilience-act), updated 2026-11-23, which names no postponement; [Regulation 2026/339](https://www.boe.es/doue/2026/339/L00001-00002.pdf), Article 1.

- **OTCenter itself:** free and open source software that its maker does not turn into money does not count as commercial activity (recital 18; [Commission page](https://digital-strategy.ec.europa.eu/en/policies/cra-open-source), documented). A price, or updates only for paying customers, changes this ([CMS](https://cms.law/en/hun/legal-updates/eu-commission-clarifies-how-cyber-resilience-act-applies-to-software-open-source-and-cloud), reported). Then the duties of a manufacturer apply. The Commission published [guidance on 2026-07-27](https://digital-strategy.ec.europa.eu/en/library/commission-publishes-new-guidance-support-timely-cyber-resilience-act-implementation); its full text was not read.
- **A factory that builds nodes for its own halls:** the act speaks of products made available on the market. Own use is excluded by name only for public bodies (recital 16, documented). For a private factory it is **unclear**; ask a lawyer.
- **A machine builder that sells machines with such nodes** is a manufacturer. OTCenter can help with proof: list of parts, versions, fingerprints, update history. It must not claim conformity.
- **EN 18031-1 to -3:2024** describe how radio devices meet the 2022/30 rules. They give no presumption of conformity if the user may leave the password unset ([Decision 2025/138](https://www.boe.es/doue/2025/138/L00001-00004.pdf), annex, documented). They address the maker of the device, not a management program.
- **Do now regardless of duty** (design): no default password, no anonymous access, signed updates, a list of parts per release (`cargo` metadata), a `SECURITY.md` with a contact, `cargo audit` in the release steps, a written support period.

## 8. Order of implementation

| Step | Content | Proof |
|---|---|---|
| 1 | `otc-sim`: small MQTT test devices (own node, Tasmota, Shelly, ESPHome style) against a broker inside the test | tests only |
| 2 | MQTT client: broker as a "connection" in the settings, TLS, user, client certificate; last-message store; online rules; publish allow-list with test | `simulated` |
| 3 | Search on the broker and show values: Home Assistant discovery, Tasmota, Shelly, Zigbee2MQTT | `simulated` with messages written after the documentation |
| 4 | HTTP reading of Shelly and Tasmota; mDNS search on a button; Modbus TCP gateways | `simulated` |
| 5 | IoT authority, join key, certificate issue and renewal | tests with a simulated node, also wrong key, used key, expired key |
| 6 | Built-in broker: 8883 with client certificates and one password per device, own rights code, limits; load test with 500 simulated nodes and a restart | tests, among them: **node A with its valid certificate claims the name of node B and is refused**, anonymous is refused, a locked-out node loses its session; measured numbers go into this file |
| 7 | Own node over MQTT: health, pins, then the load job | QEMU as in [iot-esp-derleme.md](iot-esp-derleme.md); boards stay `unverified` |
| 8 | Exception listener on 1883 | after 6 |
| 9 | OPC UA client; SNMP; raw Modbus RTU over TCP | own simulators |
| 10 | Sparkplug listener, ChirpStack, Homie, CAN in the Pi agent, cloud export | on demand |

Steps 1 to 4 are useful without any own node and without the built-in broker. Step 5 comes before 6, so that the broker never exists without real identities.

## 9. Risks

- **Young broker crate.** Many holes were found and fixed in a short time. More will follow; the missing link between certificate and device name (section 2) is in none of the 16 advisories. Way out: our module hides the crate, RMQTT or an external Mosquitto can replace it.
- **Forks with one maintainer** on both sides, client and broker.
- **One simulator, own assumptions.** Messages written after the documentation do not prove that a real Tasmota or Shelly behaves so.
- **A read-only tool in a place where writing is easy.** One wrong publish switches a relay. Allow-list, broker rights and tests must all hold.
- **OTCenter as broker becomes a single point of failure.** Say in the interface that the built-in broker is for management, not for control.
- **Trust in announcements.** Names, models and versions from the network are claims.

## 10. Open questions

1. Does an ESP8266 keep enough memory for TLS with 16 KB records beside a real sketch? Needs a board.
2. Will `mqtt5` accept a change that lets us set `max_fragment_size`, or pass a ready TLS configuration?
3. Does `mqtt5` refuse anonymous clients reliably when an own provider is set, and does `disconnect_client` end a session at once? Test before use.
4. Memory and restart time with 500 TLS connections on a typical factory computer.
5. Do any files of `async-opcua` carry the mark "Incompatible With Secondary Licenses"? If not, MPL-2.0 fits beside AGPL-3.0 (section 2).
6. Which Shelly methods only read? Take the list from the documentation when the driver is written.
7. Does the plant have a time server that IoT devices can reach?
8. Does the owner ever want to sell OTCenter or paid support? That decides the duties under the Cyber Resilience Act.

## Later downloads that need permission

Nothing was downloaded as a program. These would be needed:

- Rust packages through `cargo`: `rumqttc-v4-next` 0.35.0 (about 0.18 MB, size of 0.35.1-alpha), `mqtt5` 0.56.0 (1.04 MB), `mdns-sd` 0.23.1 (0.21 MB), each without its own dependencies; later `async-opcua` 0.20.1, `snmp2` 0.5.3. Sizes from crates.io.
- For a comparison test with a mature broker: `mosquitto-2.1.4-install-windows-x64.exe` from [mosquitto.org](https://mosquitto.org/download/), EPL-2.0 or BSD-3-Clause. Size not stated on the page.
