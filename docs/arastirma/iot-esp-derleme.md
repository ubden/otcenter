# Compiling firmware centrally and loading it into ESP devices

As of 2026-12-29. Nothing here was run: no compiler, no board, no simulator. Every number comes from a page that was read, or is computed from such numbers.

How it was read: long source files went through a reading tool that summarises and gives short quotes, not the full text. Compare both handshakes with the linked source before writing a driver.

**Second reading, same day, by somebody who did not write this note.** Both handshakes, the return to the old program, the app description, versions and download sizes were compared with the linked sources, also at tag 3.3.13, the version recommended here. What was corrected and what nobody has checked a second time is listed under "Second reading" before the sources.

Marks: **[D]** documented, read in a primary source. **[R]** reported, secondary source. **[U]** unclear, or our own conclusion that nobody has tested.

## Recommendation

1. **First tool chain: `arduino-cli` 1.6.1 with `arduino-esp32` 3.3.13 and `esp8266` 3.1.2.** It is one 21 MB program without a screen, it covers ESP8266 and eight chips of the ESP32 family, and on Windows it needs no installed Python. OTCenter starts it as a separate program. It is not bundled: the user downloads it once, or brings it on a stick.
   Take core 3.3.13, not 4.0.0: the download is 1.29 GB instead of 2.40 GB, and 4.0.0 is less than six weeks old. Only ESP32-S31 needs 4.0.0.
2. **Second, only for those who need it: ESP-IDF through Espressif's installer (EIM).** It is the only way here to ESP32-C2 and C61, to Espressif's own signed app format and to secure boot. We need it too: a network in QEMU is documented for ESP-IDF, and the switch for it was not found in the Arduino libraries.
3. **Yes to a small firmware library, "OTCenter node".** No existing network loader gives all of: signed program, bound to one device, return to the old program after a self test, pins, health. Write it as an ESP-IDF component that is an Arduino library too.
4. **Take ESPHome and Tasmota devices in as they are.** Load ready `.bin` files with the ESPHome OTA protocol (can be written in Rust) and with Tasmota's own upgrade command. Do not compile for them in the first version.
5. **Build in a cage.** By the sources read, a sketch folder can start any command on the build computer; not tried here (see "What makes a build unsafe"). Signing keys never enter the cage.
6. **USB: the `espflash` library for ESP32 chips, `esptool.exe` for ESP8266.** Reading back a whole chip works over USB only. If the chip is protected, report `Protected` and stop.
7. **"Loaded" means the device itself reports the new program's ELF SHA-256.** No answer of a loading protocol is proof.

Not chosen: PlatformIO (needs Python, runs scripts from any library), ESPHome as our compiler (same tool chain below, plus Python 3.12), Rust `esp-hal` (three common chips need a forked compiler), MicroPython/CircuitPython as the base (good later as a "files" driver).

## 1. Tool chains compared

| | Version read | Licence | Python on Windows | Chips | Verdict |
|---|---|---|---|---|---|
| arduino-cli | 1.6.1, 2026-12-17 [D][1] | GPL-3.0, or a paid licence [D][2] | no for ESP32 (`.exe` tools) [D][3]; for ESP8266 the package brings its own Python 3.7.2 [D][4] | ESP8266, ESP32, S2, S3, C3, C5, C6, H2, P4; S31 only with core 4.0.0 [D][5]. **No C2, no C61** | **first** |
| ESP-IDF | 6.1.1 (2026-11-16), 5.5.7 (2026-12-16) [D][6] | Apache-2.0 [U, licence file not opened]; compiler GPL-3.0 with GCC exception, OpenOCD GPL-2.0 [D][7] | yes, 3.10 or later; the installer adds Python and Git [D][8] | all ESP32 variants; **not ESP8266** [D][9] | second |
| PlatformIO | Core 6.2.0, 2026-09-05; platform 9.0.0 (Arduino 4.0.0, IDF 6.1.1), 2026-11-30 [D][10][11] | Apache-2.0 [D][12] | yes, 3.9 or later [D][10] | as Arduino and ESP-IDF | no |
| ESPHome | 2026.12.3, 2026-12-29 [D][13] | C++ part GPLv3, Python part MIT [D][14] | 3.12 or later; the Windows desktop app brings its own [D][15] | ESP8266, all ESP32, and others [D][16] | take devices in, do not compile |
| MicroPython | 1.29.0, 2026-08-24 [D][17] | MIT [U, not opened] | not for the device | ESP8266, most ESP32 | later, as files |
| CircuitPython | 11.0.1, 2026-12-21 [D][18] | MIT [U, not opened] | not for the device | ESP32 family; P4 and S31 alpha [D][18] | later, as files |
| Rust `esp-hal` | 1.3.0, 2026-12-08; radio crate still 1.0.0-rc.0 [D][19] | MIT or Apache-2.0 [U, not opened] | no | ESP32 family | no |

Two earlier beliefs are out of date: the official PlatformIO platform follows Arduino core 3.x and 4.x again [D][11], and ESPHome builds without PlatformIO by default since 2026.7 (ESP32) and 2026.10 (ESP8266) [D][20][21].

### Download sizes on 64-bit Windows

The Arduino package lists the tools and libraries of **all** its chips as needed [D][5]; a user reports that missing ones are fetched even if others are present [R][22] (closed by the makers as invalid, without a stated reason).

| Set | Bytes | Basis |
|---|---|---|
| arduino-cli zip | 21,511,459 | [D][1] |
| **arduino-esp32 3.3.13, everything** | **1,285,362,863** | sum of 18 entries [D][5], without `dfu-util` (size not read) |
| arduino-esp32 4.0.0, everything | 2,402,814,679 | sum of 19 entries [D][5], without `dfu-util` |
| of these: RISC-V compiler | 225,006,670 (3.3.13) / 963,974,138 (4.0.0) | [D][5][23] |
| of these: Xtensa compiler | 197,533,142 / 408,348,988 | [D][5][23] |
| **esp8266 3.1.2, everything** | **122,096,246** | sum of 5 entries [D][4] |
| ESP-IDF 6.1.1 for ESP32 only | 869,387,914 | IDF zip 327,907,855 [D][6] plus tools marked "always" [D][7]; Python packages not counted |
| ESP-IDF 6.1.1 for ESP32-C3 only | 1,409,472,465 | same |
| ESP-IDF 6.1.1 for ESP32-S3 only | 1,836,216,648 | same; the tool list asks for the RISC-V compiler on S3 too |

Libraries per chip, core 3.3.13 [D][5]: ESP32 48.5 MB, S2 46.4, S3 87.9, C3 60.6, C5 79.1, C6 69.4, H2 65.3, P4 98.0 and 97.6 (two chip revisions).

Smaller set: with our own package index that lists only some chips and leaves out debuggers, core 3.3.13 comes to 450 MB (ESP32 + S3) or 805 MB (ESP32, S3, C3, C6). Computed. That such an index works is our conclusion [U] and needs a trial.

Size on disk after unpacking was not found anywhere. ESPHome only says "multi-gigabyte" for its ESP-IDF set [D][20]. Measure before setting the free-space check.

### Work without internet

- arduino-cli looks into `directories.downloads` (default `staging` below its data folder [D][24]) before it downloads. An archive that lies there and passes its checksum is used, nothing is fetched [D][25]. All archives of the package must be there, not only some [R][22].
- **At every start arduino-cli also fetches things of its own when they are missing:** the library index, Arduino's own package index, and its built-in tools (at least `serial-discovery`, `mdns-discovery`, `serial-monitor`) [D][101][102]. They are not part of the sizes above and must be in the offline package too. Their names and sizes were not read in full [U].
- A package index may be a local file: the source handles `file://` addresses in `board_manager.additional_urls` and skips the download [D][101]. On Windows the leading slash of the path is removed when the index is updated, but not in the code that loads it at start, as far as we read it; try it on Windows [U]. These extra indexes are ignored when a sketch profile is used [D][101]; a profile names its index itself.
- **Trap: a pinned profile does not see the installed core.** With a version in the profile, arduino-cli ignores everything installed by `core install`, puts a second copy into a cache of its own and downloads the index for it if that copy is missing [D][30][103]. In a cage without network such a build fails. If the version is left out of the profile, the system-wide core is used [D][30]. Libraries can be named by a local folder with `dir:` instead of a version [D][30]. So: profile **without** a core version, libraries by `dir:`, and OTCenter itself checks before each build that exactly the expected core is installed.
- **Plan:** OTCenter's setup package holds the index files, the built-in tools and the archives with a SHA-256 list. On the factory server it fills the download folder and runs `core install --skip-post-install`. arduino-cli then checks every archive itself. Copying a finished data folder to a second computer is the other way; forum users suggest it, without proof [R][26]. **Both need a trial.**
- ESP-IDF has a documented offline route: a zip with a `.zst` archive, `eim install --use-local-archive PATH` [D][27]. Its size is not on the page.
- Set `updater.enable_notification: false`, `metrics.enabled: false` and `network.cloud_api.skip_board_detection_calls: true` [D][24], so that nothing calls out.

### Build times

No vendor figure for Windows was found. Reported: first ESP32 build 23.8 s and later builds 5.9 s on Windows 10, 11.5 s and 1.8 s on Linux, same user [R][28]; other users report minutes with a virus scanner active [R][28][29]. ESPHome measured 9.2 s cold and 2.8 s warm for ESP8266 on a fast Mac [D][21]. Plan for one build at a time, a progress view, a kept cache (`build_cache.path`) and a time limit. Do not switch the virus scanner off for the user; measure first.

### Repeatable builds

- arduino-cli can pin platform and libraries by version in a profile (`- platform: esp32:esp32 (3.3.13)`), and such a build ignores everything installed globally. Dependencies are listed by hand. The page names no checksum for a profile [D][30]. For builds without network this pinning does not fit, see "Work without internet".
- So OTCenter writes the profile itself (core without a version, libraries by local folder), compares the installed core with the expected version and stores, for every build: source, library archives with SHA-256, core version, SHA-256 of the tool archives, command line, and all results (`.bin`, `.elf`, `.map`, bootloader, partition table). Keep the `.elf`: without it a crash report cannot be read later.
- ESP-IDF: `dependencies.lock` records a hash per component and checks it [D][31]. `CONFIG_APP_REPRODUCIBLE_BUILD` removes date, time and paths; code that uses `__DATE__` stays different [D][32]. It is a build setting of ESP-IDF and is not in the common settings of the prebuilt Arduino libraries [D][33].
- Test to write: build the same project twice in different folders and compare the SHA-256. Say "repeatable" only if it passes.

## 2. What makes a build unsafe

Compiling is running foreign code. These are the ways in:

| Way in | Chain | Fact |
|---|---|---|
| `build_opt.h` in the sketch folder | arduino-esp32 | Copied by a hook and handed to GCC as `@file` [D][3]. GCC reads options from such a file, and its option `-wrapper` starts any named program [D][34]. A sketch can therefore run a command. Our conclusion from the two sources, not tried. |
| `<sketch>.ino.globals.h` | esp8266 | A Python hook turns it into a compiler option file [D][35]. Same risk. |
| `bootloader.bin`, `partitions.csv` in the sketch folder | arduino-esp32 | Take priority over those of the board [D][3]. Not a danger to the computer, but to the device. |
| `sketch.yaml` | arduino-cli | May name another package index (`platform_index_url`) [D][30]; a platform brings its own commands (recipes and hooks) [D][36]. |
| `post_install.bat` of a platform | arduino-cli | Run for any platform when interactive; `--skip-post-install` prevents it [D][36][37]. |
| `ldflags`, `precompiled` in `library.properties` | arduino-cli | Reach the linker call [D][38]. Libraries have no script hook [D][38], but the linker is started through GCC, so `-wrapper` may work here too [U]. |
| `arduino-cli.yaml` next to the sketch | arduino-cli before 1.0 | Was a real hole; since then only read when named with `--config-file` [D][39]. |
| `CMakeLists.txt`, component scripts | ESP-IDF | CMake can start programs. General knowledge, no source read [U]. |
| `extra_scripts`, `extraScript` in `library.json` | PlatformIO | Any Python, also from a library [D][40][41]. |
| `external_components` | ESPHome | Clones git folders and loads their Python; the page gives no warning [D][42]. |
| `build.rs` | Rust | Compiled and run on the build computer [D][43]. |

`#include` and `.incbin` can also pull readable files of the build computer into the firmware (general knowledge, [U]). So the cage must not be able to **read** secrets either.

### The cage on Windows

1. **Refuse before building:** `build_opt.h`, `*.globals.h`, `sketch.yaml`, `arduino-cli.yaml`, `bootloader.bin`, `private.key`, `public.key` (the ESP8266 core builds it into the program as the key for later updates [D][35]), a `hardware` folder, and libraries with `ldflags` or `precompiled`. Allow single cases after an administrator has looked at them. OTCenter writes the profile and the partition table itself.
2. **Own identity.** Start the build in an AppContainer without network rights: it blocks files, network, credentials and other processes unless granted [D][44]. Whether `cmd`, GCC and the Arduino hooks work inside one is **not known** [U]; try this first. Fallback: a separate local account without rights. Never the account of the OTCenter service.
3. **Job object:** kill on close, limits on memory, processes and time; children stay in the job unless breakaway is allowed [D][45].
4. **Folders:** tools read-only, a fresh copy of the project per build, only named result files are copied out.
5. **No `--export-binaries`:** its hooks start PowerShell [D][3]. Use `--build-path` and take the files from there.
6. **Sign outside,** in the server, after the build.
7. A build needs its own right in OTCenter, separate from loading.

## 3. Loading over the network

| Way | Sign-in | Protects the program | Return to the old program | Use in OTCenter |
|---|---|---|---|---|
| ArduinoOTA | optional password | MD5 only; signature possible if the sketch enables it [D][46][47] | exists, but cancelled at start by default (below) | for devices that already have it |
| ESPHome OTA | password (SHA-256) or Noise key, not both [D][48] | encrypted with Noise since 2026.9; signature optional [D][48][49] | on by default [D][16], **but the program confirms itself after one minute of running, or at an orderly restart, not when the network works** [D][104]. A wrong Wi-Fi setting is therefore not undone | yes, in Rust |
| Tasmota | that of its web page or MQTT | plain HTTP, "https is not supported" [D][50]; no signature mentioned | not documented; ESP32 uses a small rescue program instead of two equal halves [D][51] | yes, through its own command |
| `esp_https_ota` | TLS, server certificate | TLS; signature check optional [D][52][53] | if the bootloader option is on [D][53] | base for our library with ESP-IDF |
| Own HTTPS fetch, "OTCenter node" | TLS and signed job | signature bound to device and version | yes | **main way** |

### Return to the old program (ESP32 family)

- Two app partitions and `otadata` (two sectors, 0x2000 bytes) [D][53].
- With `CONFIG_BOOTLOADER_APP_ROLLBACK_ENABLE` a new program gets **one** start. If it resets before it calls `esp_ota_mark_app_valid_cancel_rollback()`, the bootloader goes back. The option is off by default in ESP-IDF [D][53] and on in the Arduino libraries, also in the branch for ESP-IDF 5.5 on which core 3.3.x rests [D][33].
- **Trap in Arduino:** at start the core marks the new program as valid, because `verifyOta()` returns true by default. Only a sketch that makes `verifyRollbackLater()` return true gets a real self test [D][54]. Same code in 3.3.13. Our library must do that, and it must write `extern "C" bool verifyRollbackLater()`, as Espressif's own RainMaker library does [D][105]: the core defines the function in a C file. Without `extern "C"` a C++ file defines another function, and the core goes on confirming every program (C++ rule, not tried here [U]). Test for it: load a program that never confirms, reset, and expect the old one. Any other Arduino program has in practice no return, except when it crashes before that point.
- The bootloader is not replaced by OTA. Devices with an old bootloader do not get this function that way [D][16]. ESP-IDF calls updates of bootloader and partition table unsafe: a power cut can leave the device dead [D][53]. OTCenter does not offer them over the network.
- **Settings are not rolled back.** Espressif's advisory AR2026-003 (2026-04-29): updates to certain ESP-IDF versions could break WPA3 Wi-Fi, and where wrong values had been written to NVS the return did not help. Its advice: use reaching the network or the OTA server as the checkpoint. All its issues are fixed in 5.5.3, 5.4.4, 5.3.5, 5.2.7, 5.1.7 and 6.0 [D][55].

### Signatures, secure boot, encryption

- **Secure boot v2** (ESP32-S3): RSA-3072-PSS with SHA-256, up to 3 keys, a 1216-byte signature block in its own 4 KB sector. Burning the eFuses cannot be undone; if all keys are revoked, the chip is dead [D][56].
- **Signed programs without secure boot:** same format; the running program checks the new one with its own first key. The first program must be signed too. No protection against somebody who can write the flash [D][56].
- **Which scheme on which chip**, as ESPHome uses it [D][49]: RSA-3072 on ESP32 from revision 3.0, S2, S3, C3, C5, C6, H2, P4; ECDSA-256 on C2, C5, C6, C61, H2, P4; older ESP32 only the V1 ECDSA scheme. ESP-IDF 6.1 switched ECDSA secure boot v2 off for H2, C5 and P4 in mass production [D][100], so prefer RSA there.
- **The prebuilt Arduino libraries do not enable Espressif's signed app format** (no such line in the common settings [D][33]). They offer another one: `Update.installSignature()`, compiled in only with `UPDATE_SIGN`, in 3.3.13 and 4.0.0 [D][47][57]. File format of the core's tool: program, then the signature filled with zeros to 512 bytes; RSA-PSS or ECDSA; SHA-256 by default [D][58]. That tool cuts all zero bytes at the end, so a signature that ends in zero could be refused by its own check. If we write this format, sign again when the last byte is zero.
- **Anti-rollback** burns eFuse bits, about 32 steps in a lifetime on the ESP32 [D][53]. OTCenter never burns eFuses. An older program is refused by the version in the signed job.
- **Flash encryption** cannot be undone in release mode. OTA still works: the chip encrypts while writing [D][59].

### ESP8266

- No two halves: the new program is stored behind the old one and copied over it at the next start. Old and new must fit at the same time. **No return to the old program is documented.** gzip is supported and saves room [D][60].
- Its documentation calls the MD5 and password protection "a very weak level of security" [D][60].
- Signed updates exist: RSA-2048, PKCS#1 v1.5, SHA-256 [D][60]. File: program, signature, then the length of the signature as 4 bytes, little-endian [D][61]. Automatic signing works only on Linux and Mac [D][60], so on Windows OTCenter signs itself.
- The last release of the Arduino core is 3.1.2 of **2023-03-20** [D][62]. The repository is not archived, last push 2026-11-18 [D][63].
- In the interface: "This device cannot return to the old program by itself. Somebody must be able to reach it with a cable."

### Handshake: ArduinoOTA

Device listens on UDP: 3232 (ESP32) [D][46], 8266 (ESP8266) [D][64]. The computer opens a TCP port, and **the device connects back to it**. OTCenter therefore needs a firewall rule for incoming TCP: use one fixed port, not the random 10000-60000 of `espota` [D][65].

```
1  UDP  ->  "0 40000 1048576 2fdd6851b32ae931637d4845c037b550\n"
            command (0 program, 100 file system), our TCP port, size, MD5 of the file
            30 20 34 30 30 30 30 20 31 30 34 38 35 37 36 20 32 66 64 64 ... 35 35 30 0A   (49 bytes)
2  UDP  <-  "OK"                             no password: the update starts at once
        or  "AUTH " + 64 hex characters      core 3.3.1 and later, 69 bytes
        or  "AUTH " + 32 hex characters      ESP32 core before 3.3.1, and ESP8266, 37 bytes
3  UDP  ->  "200 <cnonce> <response>\n"
4  UDP  <-  "OK"  or  "Authentication Failed"
5  TCP  <-  the device connects to our port
6  TCP  ->  the file, 1024 bytes at a time
   TCP  <-  decimal numbers without a separator while it writes, at the end "OK" or an error text
```

Response [D][46][65]; `||` joins strings, all hashes are lower-case hex text:

```
64 characters:  key      = PBKDF2-HMAC-SHA256(password = sha256(pw), salt = nonce || ":" || cnonce, 10000 rounds, 32 bytes) as hex
                response = sha256(key || ":" || nonce || ":" || cnonce)
32 characters:  response = md5(md5(pw) || ":" || nonce || ":" || cnonce)
```

Test values, computed here from these formulas (not taken from a device):

```
pw     = test-only
nonce  = 00112233445566778899aabbccddeeff00112233445566778899aabbccddeeff
cnonce = ffeeddccbbaa99887766554433221100ffeeddccbbaa99887766554433221100
sha256(pw) = bb310ae75eb4a77421ea0d52b9db9a10d93be149185126cbfdada35d55c970e9
key        = b19f7330b0da091f618e5e72b3f63cc9340e2bb80d4e594074072e3d1bde61ab
response   = 48a5ce3ba45889cd287e4df80c3d304a224104ba860aae34214f6e4472e5c81d
old way, first 32 characters of nonce and cnonce:
md5(pw)    = 543ec653cf93d81f0fde4c3e31d3ff89
response   = 410976513bc149be000f54632fc8d502
```

- The change to SHA-256 came with core 3.3.1 (2025-09-16) [D][66]; 3.3.2 (2025-10-08) brought back the old way for old devices in `espota` [D][67][68]. A stored MD5 hash is still accepted by the device with a warning [D][46]: if the SHA-256 answer fails, `espota` invites again and uses `md5(pw)` in place of `sha256(pw)` [D][65].
- **Never use step 1 as a "is it there" check.** On a device without a password it starts an update.
- `espota` returns success when the device sent anything at the end, even without "OK" [D][65]. A user saw "success" while the old program kept running [R][69]. Hence recommendation 7.
- The program travels unencrypted, protected by MD5 only [D][46].

### Handshake: ESPHome

TCP, the computer connects to the device: 3232 (ESP32), 8266 (ESP8266) [D][48]. Example without encryption, compression and extended functions, protocol 2 [D][70][71]:

```
->  6C 26 F7 5C 45                       magic
<-  00 02                                ok, version 2
->  02                                   our functions: 01 compression, 02 SHA-256 sign-in, 04 extended, 08 Noise, 10 deflate, 20 UDP
<-  40                                   header ok (46 = device takes gzip; 48 xx = extended, xx = its functions)
<-  02 + 64 hex characters               sign-in wanted, nonce       (41 = none needed)
->  64 hex characters (cnonce) + 64 hex characters: sha256(pw || nonce || cnonce)
<-  41                                   signed in
->  00 10 00 00                          size, big-endian (1 MiB)
<-  42                                   space prepared
->  32 hex characters                    MD5 of the file
<-  43
->  blocks of 8192 bytes, after each  <- 47
<-  44  45                               received, update finished
->  00
```

Same test values as above: `sha256(pw||nonce||cnonce)` = `1ad4560b7b5841fd1cda1fca789ebd5dba5666ef3886f279e9addc8b936af18d`.

Errors are bytes from 80: 82 sign-in failed, 88/89 not enough space, 8B MD5 wrong, 8D signature invalid, 93 older version, 94 encryption required, 95 busy [D][70]. The device code confirms `40` as the plain answer and `46` for compression [D][71].

**The example above is not enough for encryption.** A device offers Noise only in the extended form [D][70][71]:

```
->  0E                                   our functions: 02 + 04 extended + 08 Noise (no 01, 10 or 20: we send neither compressed nor by UDP)
<-  48 xx                                xx = its functions: 01 gzip, 02 partition access, 04 Noise, 08 deflate, 10 UDP
    Noise handshake; prologue = "NoiseOTAInit" + 6C 26 F7 5C 45 + 00 02 0E + 48 xx
    then the sign-in byte as above (41 when no password is set)
->  00 + size                            in the extended form one byte for the kind comes first: 00 program, 01 partition table, 02 bootloader
```

Send only kind 00. The other two can leave the device dead when the power fails [D][48].

With a key: Noise `NNpsk0` with ChaCha20-Poly1305, frames `01` + 16-bit length, at most 1024 bytes of text each [D][70]. Devices that demand encryption refuse the plain way, and ESPHome plans to remove the plain way in 2027.3.0 [D][48]. **So the Rust client needs Noise from the start.** The current device code knows no MD5 sign-in any more [D][71].

### Tasmota

Version 16.1.0 (2026-12-17) [D][72], GPL-3.0 [D][73]. Set `OtaUrl http://<server>/<file>.bin.gz`, then `Upgrade 1`, check with `Status 2`. Plain HTTP only. Large files on ESP8266 need the minimal program as a step in between; versions before 7 must not jump straight to the newest [D][50]. Limits for OTCenter's file address: `OtaUrl` holds at most 100 characters [D][106]. With a file that is not gzipped the device may first ask for a **second** file, `<name>-minimal.bin` [D][50], so an address that works once would break the update: serve `.bin.gz` (needs Tasmota 8.2 or later on the device [D][50]) and close the address by time and device, not after the first fetch. Tasmota fetches by plain HTTP, but OTCenter opens plain HTTP only on the same computer (`docs/mimari.md`). This way therefore needs a separate listener that serves nothing but released program files, switched on by an administrator. Decision of the owner.

## 4. Loading and reading over USB

| | esptool | `espflash` crate | esptool-js |
|---|---|---|---|
| Version | 5.7.0, 2026-11-24, Windows zip 64.9 MB; the Arduino package brings 5.3.1 [D][74][5] | 4.7.0, 2026-10-29 [D][75] | not read |
| Licence | GPL-2.0 or later [D][76] | MIT or Apache-2.0 [D][75]; `serialport` 4.10.1 is MPL-2.0 [D][77] | Apache-2.0 [D][78] |
| Chips | ESP8266 [D][79] and the ESP32 family | ESP32 family incl. C2, C61, P4, S31; **no ESP8266** [D][80] | both, judging by its files [D][78] |
| Read back | yes | yes (`read-flash`) [D][80] | yes [D][78] |
| Use | separate program, for ESP8266 | **library in our program** (`default-features = false`, feature `serialport`) | later: only Chrome and Edge from 89 [D][78] |

- The board is on the desk, not at the server. So the USB part belongs into `otc-bridge` as well as into the server.
- Most boards enter loading mode by themselves through DTR/RTS; others need the BOOT button [D][81]. Show that step in words.
- Reading time, computed for 10 bits per byte: 4 MB in 91 s at 460,800 baud or 46 s at 921,600; 16 MB in 182 s at 921,600. Real times are longer.

### Reading back: what is possible

1. **USB, open chip:** a complete image including bootloader, partition table, both programs and settings. It contains Wi-Fi and MQTT passwords in NVS. Treat it like a password file: encrypted store, own right to download, never into git.
2. **Ask before reading.** `GET_SECURITY_INFO` (0x14) returns flags, the encryption counter and the key purposes [D][82]. In `espflash`: `SECURE_BOOT_EN` bit 0, `SECURE_DOWNLOAD_ENABLE` bit 2 [D][83]. Encryption is on when the counter has an odd number of set bits [D][59]. **The first ESP32 and the ESP8266 do not know this command** [D][107][108]. On the ESP32 read the eFuses instead, as `espefuse summary` does: `FLASH_CRYPT_CNT` (7 bits, odd = encrypted), `ABS_DONE_0` and `ABS_DONE_1` (secure boot V1, V2), `UART_DOWNLOAD_DIS` (only from chip version 3) [D][109][110]. No answer to the query on any other chip means "unknown": do not read. For the ESP8266 the page describes no protection against reading [D][108]. Never call an `espefuse` command that burns.
3. **Protected chips.** In Secure Download Mode only synchronising, baud rate, flash parameters, plain writing and the security query are allowed; reading returns an error [D][82]. With flash encryption the reading is the encrypted content [R][84]; the vendor says that reading the flash out does not recover most of the content [D][59]. Loading mode can also be switched off for good [D][59]. Flash encryption does **not** cover NVS [D][59], so an image from an encrypted chip can still hold Wi-Fi passwords in clear text. In all these cases: `Protected`, no attempt with own stub code.
4. **Network, other people's firmware:** no reading. ArduinoOTA and ESPHome OTA only write. The backup of such a device is the file that OTCenter loaded, plus its settings where the firmware gives them.
5. **Network, OTCenter node:** partition by partition with SHA-256. **Limit:** `esp_partition_read()` returns encrypted partitions *decrypted* [D][59]. A node on a chip with flash encryption must therefore refuse and answer `Protected`; otherwise our own library would be the way around the protection. NVS is left out by default.

### Fingerprint of a program

The app description lies at a fixed place in every ESP-IDF and Arduino-ESP32 program [D][85][86]; core 4.0.0 writes the ELF hash to 0xB0 [D][3]. Offsets from the start of the `.bin`, computed from the structures:

| Offset | Size | Content |
|---|---|---|
| 0x00 | 1 | `E9` |
| 0x0C | 2 | chip, little-endian: ESP32 0000, S2 0002, C3 0005, S3 0009, C2 000C, C6 000D, H2 0010, P4 0012, C61 0014, C5 0017, S31 0020 [D][87] |
| 0x0F / 0x11 | 2 / 2 | lowest / highest chip revision the program is made for, little-endian [D][87] |
| 0x17 | 1 | 1 = SHA-256 of the image is appended |
| 0x20 | 4 | `32 54 CD AB` (0xABCD5432) |
| 0x24 | 4 | security version |
| 0x30 | 32 | version |
| 0x50 | 32 | project name |
| 0x70 / 0x80 | 16 / 16 | build time / date, may be empty |
| 0x90 | 32 | ESP-IDF version |
| 0xB0 | 32 | **SHA-256 of the ELF file** |

- The ELF SHA-256 is the fingerprint. It ties the running device to the stored build.
- Check the chip number **and the chip revision** before every load, so that a wrong program is refused before it is sent. The number alone is not enough: ESP32-P4 has two sets of libraries for two revisions [D][5] but only one chip number [D][87].
- In Arduino programs version and project name come from the library build, not from the sketch [R][88]. The structure is defined "weak" [D][89], so our library can set its own values [U, try it].
- ESP8266 programs have no such block. Our library reports the build number and SHA-256 itself.

## 5. The way for OTCenter

### Steps

1. Read app description, chip, partition table and SHA-256 from `.bin` files. No device needed, testable with files.
2. Rust clients for ArduinoOTA and ESPHome OTA (with Noise), both sides in `otc-sim`. They write to devices, so they go through `Writer` with `MaintenancePermit`; the monitoring drivers get none of these commands.
3. Tool chain setup with consent: list of files, sizes, licences, SHA-256; import from a stick.
4. Cage and `arduino-cli`. First test: a sketch with a harmless `build_opt.h` that tries to create a file. It must fail.
5. OTCenter node, tested in QEMU. Then USB.

### OTCenter node

- **Contents:** MQTT with TLS, health (free memory, reset reason, signal, uptime, ELF SHA-256), pins, load, partition reading. No web server: the Arduino `WebServer` had critical advisories in 2026 (stack overflow GHSA-8cmm-3887-r32j, core 3.3.7 and earlier; sign-in bypass GHSA-w887-pg2w-mfj2, core 3.3.11 and earlier) [D][90][91]. Core 3.3.13 is newer than both.
- **Loading order:**
  1. OTCenter sends a **signed job**: device id, chip, project, version, size, SHA-256, address, valid until, number that never repeats.
  2. The node checks signature, own id, chip, version, room and time, then fetches the file by HTTPS with a pinned certificate into the free partition.
  3. It compares the SHA-256 and reports "ready". Nothing has changed yet.
  4. A person releases the restart. Outputs go to the state that the sketch names as safe.
  5. The new program starts unconfirmed, reaches Wi-Fi and MQTT, and reports its ELF SHA-256. OTCenter answers. Only then does it mark itself valid.
  6. No answer within the set time: restart into the old program, OTCenter shows "returned".
- **Signature:** ECDSA P-256 with SHA-256 over the job, which contains the hash of the file. In ESP-IDF 6 most of the older mbedTLS functions are gone in favour of PSA [D][92]; keep the check behind one function so that cores 3.3 and 4.0 both work.
- **ESP8266:** same job, core's own signed update, no step 5 and 6. Say so.
- **Licence:** choose a permissive one (for example Apache-2.0) for this library, separate from the server's AGPL-3.0. It is linked into the user's own programs, and with AGPL those would come under AGPL when passed on. The owner decides.

### Trying it without hardware

Espressif's QEMU has Windows builds of 36 to 38 MB for ESP32, S3 and C3 [D][7][93][94], emulates eFuses and secure boot v2 [D][93], and has a network card `open_eth` for TCP and UDP [D][95]. This needs `CONFIG_ETH_USE_OPENETH`, off by default and only for QEMU [D][96], and not found in the settings of the Arduino libraries [D][33]. So:

- Loading, wrong signature, return to the old program, power cut during writing: test with an **ESP-IDF** build of the library in QEMU.
- Arduino builds: test that they compile, and the app description. Whether they start in QEMU is [U].
- ESP8266, Wi-Fi, real pins: no simulator here. Stay `unverified`.
- A pass in QEMU is `simulated`, not proof on a board.

## Licences of what would be passed on

| Part | Licence | Consequence |
|---|---|---|
| arduino-cli | GPL-3.0 [D][2] | Started as a separate program, fetched by the user. If we shipped it: add its source offer. Do not link it. |
| arduino-esp32, esp8266 core | LGPL-2.1 [D][97][63] | Becomes part of the user's firmware. |
| GCC for ESP | GPL-3.0 with exception [D][7] | The exception covers compiled programs. |
| ESPHome runtime | GPLv3 [D][14] | Firmware built with ESPHome contains GPLv3 code. OTCenter only loads files the user already has. |
| espflash | MIT or Apache-2.0 [D][75] | Free to link. |

This is a reading of licence names, not legal advice. The GNU licence FAQ could not be opened today.

## Risks

- **RISC-V compiler for core 4.0.0 is a 964 MB zip.** If 3.3.x is no longer cared for, the download doubles. ESP-IDF 5.5 is supported for 30 months [D][98] from 2025-07-21 [D][99], which gives January 2028 (computed). How long Arduino 3.3.x follows is not written anywhere we read.
- **"Return to the old program" is three different things.** OTCenter node: after contact with OTCenter. ESPHome: after one minute of running. Plain Arduino: in practice not at all. The interface must name the kind for each device and never show one common tick.
- **ESP8266 is a dead end for safety:** old core, Python 3.7.2 in its tools, no return. Read and maintain, do not recommend for new devices.
- **Loading stops the machine.** The device restarts, and outputs may move. Same care as a PLC program load: permit, reason, second look.
- **Loss of the signing key** means every device must be loaded by cable [D][49]. Put the key into the vault and its backup, and give each node a second, unused public key.
- **Wi-Fi passwords in program files and backups.** Do not build them in; load them once by USB into NVS.

## Open questions

1. Do `cmd`, GCC and the Arduino hooks run inside an AppContainer? Decides the cage.
2. Does the offline setup from a filled download folder work on Windows, with a local index file and with a cut-down index? Which built-in tools and indexes must lie there as well, and how large are they?
3. Size on disk and real build times on this computer.
4. Does an Arduino build with 3.3.13 come out identical twice?
5. Does our own `esp_app_desc` in a library replace the weak one in core 3.3.13?
6. Does an Arduino image start in QEMU?
7. Is a build on the factory server acceptable at all, or only on an engineering computer through `otc-bridge`?
8. Licence of the node library (owner).
9. May OTCenter open a plain HTTP listener for Tasmota devices (owner)?

## Second reading

**Confirmed in the sources, value by value:** arduino-cli 1.6.1, date and size; core 3.3.13 and 4.0.0, dates and archive sizes; both compiler archives for 3.3.13; the sums 1,285,362,863 and 122,096,246 and the ESP-IDF sum for ESP32 add up from the listed parts (of these parts the core, the chip libraries and the compilers were compared with the release pages; debuggers, small tools, the ESP8266 set and the ESP-IDF tools were not); ArduinoOTA in 3.3.0 (MD5), 3.3.1, 3.3.13 and 4.0.0 (PBKDF2, 10,000 rounds), in `espota.py` and on ESP8266; all test values of both handshakes (recomputed); ESPHome constants and order of steps; `espota` reports success without "OK"; app description, offsets and chip numbers; rollback option and Arduino's self-confirmation; Secure Download Mode on S3; decrypted partition reads; secure boot v2 on S3; the 512-byte signature of `Update`; ESP8266 signature format; signature schemes per chip; advisory AR2026-003; ECDSA note of ESP-IDF 6.1; esptool 5.7.0, espflash 4.7.0, ESPHome 2026.12.3, Tasmota 16.1.0, PlatformIO 6.2.0 and 9.0.0.

**Corrected or added:** pinned profile against offline core; what arduino-cli fetches at start; `extern "C"`; extended form of the ESPHome handshake; when ESPHome confirms a program; Tasmota address limits; protection query missing on ESP32 and ESP8266; NVS outside flash encryption; revision check for ESP32-P4; versions in the advisories.

**Not read a second time, so still resting on the first reading only:** total for core 4.0.0 and the ESP-IDF sums for C3 and S3; build times; EIM offline route; `CONFIG_ETH_USE_OPENETH` and the network in QEMU; `open_eth` page; AppContainer and job object pages; most licences; MicroPython, CircuitPython, `esp-hal`, esptool-js, `serialport`; ESPHome building without PlatformIO. The Safeboot page was read again: it does not say what happens after a failed update.

**No verdict possible without a trial:** `-wrapper` through `build_opt.h`, builds in an AppContainer, offline setup, own `esp_app_desc`, Arduino images in QEMU.

## Sources

All read on 2026-12-29 unless marked.

1. https://api.github.com/repos/arduino/arduino-cli/releases/latest
2. https://github.com/arduino/arduino-cli
3. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/platform.txt and `/3.3.13/platform.txt`
4. https://arduino.esp8266.com/stable/package_esp8266com_index.json
5. https://espressif.github.io/arduino-esp32/package_esp32_index.json
6. https://api.github.com/repos/espressif/esp-idf/releases
7. https://raw.githubusercontent.com/espressif/esp-idf/v6.1.1/tools/tools.json
8. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32/get-started/windows-setup.html
9. https://raw.githubusercontent.com/espressif/esp-idf/master/README.md
10. https://api.github.com/repos/platformio/platformio-core/releases
11. https://api.github.com/repos/platformio/platform-espressif32/releases
12. https://raw.githubusercontent.com/platformio/platformio-core/develop/LICENSE
13. https://api.github.com/repos/esphome/esphome/releases
14. https://raw.githubusercontent.com/esphome/esphome/release/LICENSE
15. https://esphome.io/guides/installing_esphome/
16. https://esphome.io/components/esp32/
17. https://api.github.com/repos/micropython/micropython/releases
18. https://api.github.com/repos/adafruit/circuitpython/releases
19. https://api.github.com/repos/esp-rs/esp-hal/releases ; forked compiler for ESP32, S2, S3: https://docs.espressif.com/projects/rust/book/getting-started/toolchain.html
20. https://esphome.io/blog/2026/07/15/esphome-2026-7/
21. https://www.esphome.io/blog/2026/10/21/esphome-2026-10/
22. https://github.com/arduino/arduino-cli/issues/3011
23. https://api.github.com/repos/espressif/crosstool-NG/releases/tags/esp-15.2.0_20251204
24. https://arduino.github.io/arduino-cli/1.6/configuration/
25. https://raw.githubusercontent.com/arduino/arduino-cli/v1.6.1/internal/arduino/resources/download.go and `helpers.go` in the same folder
26. https://forum.arduino.cc/t/arduino-cli-work-offline/1393053
27. https://docs.espressif.com/projects/idf-im-ui/en/latest/offline_installation.html
28. https://forum.arduino.cc/t/why-is-the-compiler-so-slow/676567
29. https://forum.arduino.cc/t/long-compile-arduino-ide/1380531
30. https://arduino.github.io/arduino-cli/1.6/sketch-project-file/
31. https://docs.espressif.com/projects/idf-component-manager/en/latest/reference/dependencies_lock.html
32. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32s3/api-guides/reproducible-builds.html
33. https://raw.githubusercontent.com/espressif/esp32-arduino-lib-builder/master/configs/defconfig.common and the same file in the branch `release/v5.5` (present state, not that of a release)
34. https://gcc.gnu.org/onlinedocs/gcc-15.2.0/gcc/Overall-Options.html
35. https://raw.githubusercontent.com/esp8266/Arduino/3.1.2/platform.txt
36. https://arduino.github.io/arduino-cli/1.6/platform-specification/
37. https://arduino.github.io/arduino-cli/1.6/commands/arduino-cli_core_install/
38. https://arduino.github.io/arduino-cli/1.6/library-specification/
39. https://github.com/arduino/arduino-cli/issues/758
40. https://docs.piolabs.com/core/scripting
41. https://docs.platformio.org/en/latest/manifests/library-json/fields/build/extrascript.html (search excerpt only)
42. https://esphome.io/components/external_components/
43. https://doc.rust-lang.org/cargo/reference/build-scripts.html
44. https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation
45. https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects
46. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/libraries/ArduinoOTA/src/ArduinoOTA.cpp
47. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/libraries/Update/src/Update.h
48. https://esphome.io/components/ota/esphome/ ; encryption since 2026.9: https://esphome.io/blog/2026/09/16/esphome-2026-9/
49. https://esphome.io/components/esp32/ (section on signed OTA)
50. https://tasmota.github.io/docs/Upgrading/
51. https://tasmota.github.io/docs/Safeboot/
52. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32s3/api-reference/system/esp_https_ota.html
53. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32/api-reference/system/ota.html
54. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/cores/esp32/esp32-hal-misc.c and `/3.3.13/cores/esp32/esp32-hal-misc.c` ; it tests the old option name, which ESP-IDF maps to the new one: https://raw.githubusercontent.com/espressif/esp-idf/v6.1.1/components/bootloader/sdkconfig.rename
55. https://documentation.espressif.com/AR2026-003_OTA_Bug_Advisory_for_WPA3-SAE_H2E_Configuration_Issues_in_ESP-IDF_EN.pdf
56. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32s3/security/secure-boot-v2.html
57. https://raw.githubusercontent.com/espressif/arduino-esp32/3.3.13/libraries/Update/src/Update.h
58. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/tools/bin_signing.py
59. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32s3/security/flash-encryption.html
60. https://arduino-esp8266.readthedocs.io/en/latest/ota_updates/readme.html
61. https://raw.githubusercontent.com/esp8266/Arduino/3.1.2/tools/signing.py
62. https://api.github.com/repos/esp8266/Arduino/releases
63. https://api.github.com/repos/esp8266/Arduino
64. https://raw.githubusercontent.com/esp8266/Arduino/master/libraries/ArduinoOTA/ArduinoOTA.cpp
65. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/tools/espota.py
66. https://raw.githubusercontent.com/espressif/arduino-esp32/3.3.1/libraries/ArduinoOTA/src/ArduinoOTA.cpp ; date: https://api.github.com/repos/espressif/arduino-esp32/releases/tags/3.3.1
67. https://github.com/espressif/arduino-esp32/pull/11862
68. https://api.github.com/repos/espressif/arduino-esp32/releases/tags/3.3.2
69. https://github.com/espressif/arduino-esp32/issues/11935
70. https://raw.githubusercontent.com/esphome/esphome/release/esphome/espota2.py
71. https://raw.githubusercontent.com/esphome/esphome/release/esphome/components/esphome/ota/ota_esphome.cpp
72. https://api.github.com/repos/arendst/Tasmota/releases
73. https://raw.githubusercontent.com/arendst/Tasmota/development/LICENSE.txt
74. https://api.github.com/repos/espressif/esptool/releases
75. https://crates.io/api/v1/crates/espflash
76. https://raw.githubusercontent.com/espressif/esptool/master/README.md
77. https://crates.io/api/v1/crates/serialport
78. https://raw.githubusercontent.com/espressif/esptool-js/main/README.md
79. https://docs.espressif.com/projects/esptool/en/latest/esp8266/esptool/basic-commands.html
80. https://raw.githubusercontent.com/esp-rs/espflash/main/espflash/README.md
81. https://docs.espressif.com/projects/esptool/en/latest/esp32s3/advanced-topics/boot-mode-selection.html
82. https://docs.espressif.com/projects/esptool/en/latest/esp32s3/advanced-topics/serial-protocol.html
83. https://raw.githubusercontent.com/esp-rs/espflash/main/espflash/src/connection/mod.rs
84. https://esp32.com/viewtopic.php?p=151439 (search excerpt only)
85. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32/api-reference/system/app_image_format.html
86. https://raw.githubusercontent.com/espressif/esp-idf/v6.1.1/components/esp_app_format/include/esp_app_desc.h
87. https://raw.githubusercontent.com/espressif/esp-idf/v6.1.1/components/bootloader_support/include/esp_app_format.h
88. https://community.platformio.org/t/how-to-set-app-version-in-app-description-block-to-avoid-ota-downgrade/47497 (search excerpt only)
89. https://raw.githubusercontent.com/espressif/esp-idf/v6.1.1/components/esp_app_format/esp_app_desc.c
90. https://github.com/espressif/arduino-esp32/security/advisories
91. https://github.com/espressif/arduino-esp32/security/advisories/GHSA-w887-pg2w-mfj2
92. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32/migration-guides/release-6.x/6.0/security.html
93. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32s3/api-guides/tools/qemu.html
94. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32c3/api-guides/tools/qemu.html
95. https://raw.githubusercontent.com/espressif/esp-toolchain-docs/main/qemu/esp32/README.md
96. https://raw.githubusercontent.com/espressif/esp-idf/v6.1.1/components/esp_eth/Kconfig
97. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/LICENSE.md
98. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32/versions.html
99. https://api.github.com/repos/espressif/esp-idf/releases/tags/v5.5
100. https://api.github.com/repos/espressif/esp-idf/releases/tags/v6.1
101. https://raw.githubusercontent.com/arduino/arduino-cli/v1.6.1/commands/instances.go
102. https://raw.githubusercontent.com/arduino/arduino-cli/v1.6.1/internal/arduino/cores/packagemanager/loader.go
103. https://raw.githubusercontent.com/arduino/arduino-cli/v1.6.1/internal/arduino/cores/packagemanager/profiles.go
104. https://esphome.io/components/safe_mode/
105. https://raw.githubusercontent.com/espressif/arduino-esp32/4.0.0/libraries/RainMaker/src/RMaker.cpp
106. https://tasmota.github.io/docs/Commands/
107. https://docs.espressif.com/projects/esptool/en/latest/esp32/advanced-topics/serial-protocol.html
108. https://docs.espressif.com/projects/esptool/en/latest/esp8266/advanced-topics/serial-protocol.html
109. https://docs.espressif.com/projects/esptool/en/latest/esp32/espefuse/summary-cmd.html
110. https://docs.espressif.com/projects/esp-idf/en/v6.1.1/esp32/security/flash-encryption.html
