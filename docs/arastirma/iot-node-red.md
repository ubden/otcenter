# Node-RED in OTCenter

As of 2026-12-29. Nothing here was run: no Node-RED, no ESP, no Raspberry Pi. Sizes and versions come from pages that were read, or are computed from them.

How it was read: long source files and pages went through a reading tool that summarises and gives short quotes. The Node-RED source was read on the `master` branch on the day 5.0.12 was current; older versions can behave differently. Compare with the linked source before writing the driver.

Checked a second time by another reader on 2026-12-29. Changed by that check: the live connection can **crash** older runtimes that have no sign-in (section 3), the sign-in limit differs between versions, wording on the attack of 2026-10-30, ESPHome Device Builder. Not checked again, among others: sizes in the table except Node.js, Docker images, the difference rule of the editor, FUXA source, FlowFuse apart from licence and version.

Marks: **[D]** documented, read in a primary source. **[R]** reported, secondary source or search extract. **[U]** unclear, or our own conclusion that nobody has tested.

## Recommendation

**Short answer to "how can we use Node-RED for the software of the devices?"** For Raspberry Pi and industrial PCs: yes, it runs there and OTCenter should manage it. For ESP boards: no. Node-RED needs Node.js 22.9 or later [D][1]; an ESP cannot run that. Node-RED can only talk to an ESP over the network, and then the machine depends on the network.

1. **Build role 1 first: OTCenter manages Node-RED runtimes that are already in the plant.** Health, history with a readable difference per tab and node, backup, comparison with what runs, restore to one runtime. It needs only documented HTTP calls and fits the existing `Driver` and `Writer`.
2. **The most useful single check is "is this editor open?"** An open Node-RED lets anybody on the network run commands on that computer. This has been exploited automatically since at least 30 October 2026 [D][2]. Siemens, Pilz and KUNBUS each had a CVSS 10.0 advisory because Node-RED ran on their devices without sign-in [D][3][4][5].
3. **Role 2, a local Node-RED started by OTCenter: later, optional, off by default.** Only as a separate program, under its own Windows account, on its own port, with two locks. Another open source SCADA program built Node-RED in behind its own sign-in and got a CVSS 9.5 hole from it in February 2026 [D][6].
4. **Role 3, writing ESP software in Node-RED: no.** Logic that a machine needs runs on the ESP itself. Node-RED gets the data by MQTT and may do what can wait: messages, records, displays.
5. **Role 4, an own flow editor for ESP: not now.** Start with a form for pins and settings and a short table of rules that the own firmware carries out by itself. A real flow editor is a PLC programming tool; decide on it after the rule table has been used.
6. **Do not rebuild FlowFuse.** It hosts and serves fleets of Node-RED better than we will. OTCenter's own point is that Node-RED stands next to the PLC, the panel and the Pi in one health view and one history.

Urgent for the first release: **Node-RED 4.x reaches its end of life on 2026-12-31** [D][7], two days after this note. Every runtime still on 4.x will then show "version no longer supported". Word it as a hint with the date, not as a fault.

## 1. State now

| Question | Finding |
|---|---|
| Version | 5.0.12, 2026-12-18 [D][8]. 4.1.20 came out the same day for the old line [D][9] |
| Support | 5.x since 2026-06-09, no end date given. 4.x ends 2026-12-31, 3.x ended 2025-06-30. The page says the dates may change [D][7] |
| Node.js | 5.x needs 22.9 or later, 24 is recommended; 4.x needed 18 [D][1][10][11] |
| End of Node.js lines | 20: 2026-04-30 (over). 22: 2027-04-30. 24: 2028-04-30. 26 (long-term support since 2026-10-28): 2029-04-30 [D][12] |
| Licence | Apache-2.0 [D][8]. No NOTICE file in the root of the repository [D][13] |
| Telemetry | Off until the user agrees (question at first start, 4.1 and later). `--no-telemetry` or `telemetry.enabled: false` switches it off for good [D][14] |

### Size and memory

| What | Size | Basis |
|---|---|---|
| Node.js 24.24.0 for Windows, zip | 38 MB | [D][15] |
| Main Node-RED packages plus the bundled npm, unpacked | 50.0 MB | sum of 7 npm entries [D][8][16]; `@node-red/util` and all other dependencies **not** counted |
| Docker image 5.0.12, compressed | 239 MB (amd64), 229 MB (arm64); `minimal` 125 and 124 MB | [D][17] |
| Memory limit the Linux installer sets | 256 MB below about 894 MB RAM, then 512, 1024, 2048 | [D][18] |
| Memory in use, small flows | 70 to 150 MB | [R] forum posts on old versions [19]. No figure for 5.x found. Measure |

### Windows and Raspberry Pi

- **Windows:** the documentation covers Windows 10, installation by npm and start by Task Scheduler. It describes no Windows service [D][20]. Windows Server and Windows 11 are not named.
- **Raspberry Pi**, combined from our board list and the Node.js downloads:

| Models | Node-RED 5 | Basis |
|---|---|---|
| 3B, 3B+, 3A+, Zero 2 W, 4, 5, CM3, CM4, CM5 with 64-bit system | yes, Node.js 24 | arm64 build exists [D][15]. See the contradiction below |
| 2B rev 1.1, or any newer model with a 32-bit system | only with Node.js 22, until 2027-04-30 | ARMv7 build exists for 22 [D][21], not for 24 [D][15] |
| 1, Zero, Zero W, CM1 (ARMv6) | do not recommend | the project says ARMv6 is "no longer" supported with Node 24 [D][22]; its installer still fetches unofficial Node 22 builds after a warning [D][18] |

  **Contradiction:** the Node-RED 5.0 announcement says models "3b or earlier" cannot run a 64-bit system [D][11]. Raspberry Pi's own page names the Pi 3 as a 64-bit model [D][23]. We follow Raspberry Pi. With 1 GB RAM or less it will be tight [U].
- **Possible trap [U]:** the Linux installer leaves an existing Node.js 20 in place [D][18], but Node-RED 5 needs 22.9. We did not check what happens then.

### Licence together with AGPL-3.0

- Apache-2.0 code may go into a GPLv3 work, not the other way round [D][24]. AGPL-3.0 is not named on that page. The FSF pages could not be reached today, so ask before linking the two **[U]**.
- We do not need that. Node-RED as its own process, reached by HTTP, is a separate program. AGPL-3.0 section 5 calls such a collection an "aggregate" and does not extend to the other parts (text in our own `LICENSE`). That starting it as a child process stays on this side is our reading [U].
- If we ever pass Node-RED on: include the Apache licence text, keep the copyright notices, mark changed files [D][25]. The same goes for every npm package in the bundle; npm itself is Artistic-2.0 [D][16]. That list has to be generated. **Simpler: do not bundle, let the user fetch it or bring it on a stick.**
- Our own nodes: publish them under Apache-2.0, not AGPL, because they load into other people's Node-RED. The owner decides.

### The name

"Node-RED" is a registered word mark of the OpenJS Foundation, the logo is an unregistered mark [D][26]. The policy of the foundation [D][27]:

- Not in our product name, not in a domain, not altered. Correct: "OTCenter for Node-RED", "compatible with Node-RED". Wrong: "Node-RED OTCenter".
- ® at the first mention, a notice of the owner, never more prominent than our own name, no hint of approval.
- Logos in marketing only with written permission. We use plain text anyway.

Notice for the "about" page: *Node-RED is a registered trademark of the OpenJS Foundation. OTCenter is not affiliated with it.*

## 2. Security

### Why an open editor is remote code execution

- A new installation has no sign-in: anyone who can reach the address can open the editor and deploy [D][28]. By default it listens on all IPv4 interfaces, port 1880 [D][29].
- An `exec` node runs commands. One `POST /flows` with an `inject` node and an `exec` node is enough; it runs as soon as it is deployed. This is exactly the attack recorded on 2026-10-30 [D][2].
- The project does not see this as a flaw: whoever may edit flows may run code, by design; reports that depend on missing sign-in are not accepted [D][30].
- Function nodes give no protection. Node.js says of its `vm` module: "not a security mechanism" [D][31]. That Function nodes use it is our knowledge, not read here [U].

**Rule for OTCenter: the right to deploy a flow equals the right to run any command on that computer.** Treat it like program loading, not like a setting.

### The last two years

| Date | What | Mark |
|---|---|---|
| 2025-05-01 | KUNBUS Revolution Pi, no sign-in by default, CVE-2025-24522, CVSS 10.0 (v3.1) | [D][5] |
| 2025-07-01 | Pilz IndustrialPI 4, same cause, CVE-2025-41656, CVSS 10.0 | [D][4] |
| 2026-02-09 | FUXA (SCADA) with Node-RED built in, sign-in bypass, CVE-2026-25938, CVSS 9.5, versions 1.2.8 to 1.2.10 | [D][6] |
| 2026-06-05 | Projects function handed unchecked values to git, a signed-in user could run commands; 0.18.0 to 4.1.10, fixed in 4.1.11. No CVE seen | [R][32]; fix named in the changelog [D][10] |
| 2026-08-11 | Siemens SIMATIC IoT2050 with Node-RED, CVE-2026-58115, CVSS 10.0. Fixed in Industrial OS V4.3.4-1; **no fix for the Example Image** | [D][3] |
| 2026-10-21 | 5.0.9: one `{"auth": ...}` message on `/comms` no longer ends a runtime without sign-in. The 4.x line got the fix only on 2026-12-18 with 4.1.20 | [D][9][91] |
| 2026-10-30 | VulnCheck records an attack on its decoy: one `POST /flows`, then a Linux bot is loaded. Whether it was the first anywhere is not said | [D][2] |
| 2026-11-17 | 5.0.10 and 4.1.18: denial of service by compressed requests | [D][9][10] |
| 2026-11-19 | JPCERT/CC warns; hosts in Japan were targeted. It cites a study of 9 November that found crypto miners, remote control programs and rootkits on open Node-RED computers | [D][33], the study itself [R] |
| 2026-12-16 | 5.0.11 and 4.1.19: large hardening batch (origin check, sign-in limit, file rights, links in projects) | [D][34] |

- The project itself lists only two advisories, both from 2021 [D][35]. **Its fixes appear in changelogs without advisories. A CVE search alone will miss them; compare versions.**
- **CVE-2026-71269** ("path traversal in the library") still stands in several databases. The CVE record was **rejected** on 2026-09-16 [D][36]. Do not show it.

### Settings OTCenter should ask for

Shown as steps with the reason, never changed by us in the first version:

| Setting in `settings.js` | Why |
|---|---|
| `adminAuth` with a bcrypt password; an own account with `permissions: "read"` for OTCenter | closes the hole [D][28] |
| `uiHost: "127.0.0.1"` where the bridge runs on the same computer | nothing is open on the network [D][29] |
| `https` where it must be reachable | otherwise password and token cross the network in clear text |
| own `credentialSecret`, kept in OTCenter's vault | without it a restore can lose all passwords, see section 3 |
| `httpNodeAuth` | protects pages made by flows; `adminAuth` does not [D][28] |
| `externalModules.palette.allowInstall: false`, `functionExternalModules: false` | nobody loads packages from the internet by the way [D][29] |
| `logging.console.audit: true` | shows who deployed; off by default [D][29] |

## 3. Interfaces

### Admin HTTP API

Paths are relative to `httpAdminRoot`. Rights as found in the source [D][37].

| Call | Right | Use | In the driver |
|---|---|---|---|
| `GET /auth/login` | none | `{}` means **no sign-in**; otherwise the kind of sign-in [D][38] | allow |
| `POST /auth/token` | none | form body `client_id=node-red-admin&grant_type=password&scope=read&username=...&password=...`; answer `access_token`, `expires_in: 604800`, `Bearer` [D][38] | allow |
| `POST /auth/revoke` | signed in | body `token=...` [D][38] | allow |
| `GET /settings` | `settings.read` | version, own rights, open stores, project [D][39] | allow |
| `GET /diagnostics` | `diagnostics.read` | see below | allow |
| `GET /flows` with `Node-RED-API-Version: v2` | `flows.read` | `{"rev": "...", "flows": [...]}` [D][40] | allow |
| `GET /flows/state` | `flows.read` | `start`, `stop`, `safe` | allow |
| `GET /nodes`, `GET /plugins` | `nodes.read`, `plugins.read` | installed modules with version; send `Accept: application/json` [U] | allow |
| `POST /flows` | `flows.write` | replaces everything | **writer only** |
| `POST /flows/state` | `flows.write` | only if `runtimeState.enabled`, off by default [D][29] | not in version 1 |
| `POST/PUT/DELETE /flow/:id` | `flows.write` | one tab. The page shows no `rev` and no conflict answer [D][41] | **do not use** |
| `POST /nodes` | `nodes.write` | installs a package, also as a `.tgz` upload [D][42] | block |
| `/context/...`, `/library/...`, `/credentials/...`, `/projects/...` | various | may hold process data or secrets | block |

Details that decide the design:

- **`rev`** is today the SHA-256 of the flows as JSON, **without the passwords** [D][43]. The documentation says not to rely on its form [D][40]. Use it as an opaque fingerprint. A changed password does not change it: say "flows unchanged", never "nothing changed".
- **`POST /flows`** with `v2` and `rev`: if somebody deployed in the meantime the answer is 409. Without `rev` it overwrites [D][44]. **OTCenter always sends `rev`, there is no "force".** `Node-RED-Deployment-Type` is `full` (default), `nodes`, `flows` or `reload` [D][44].
- **200 does not mean it runs.** If a node type is missing, the flows are saved, nothing starts, and `GET /flows/state` still says `start` [D][45]. Check it yourself: every `type` in the flows must be offered by `GET /nodes`.
- **Do not sign in at every poll, and never repeat a wrong password.** The limit depends on the version, always within 10 minutes:

  | Version | Limit | Source |
  |---|---|---|
  | 5.0.11, 4.1.19 and newer | 5 failed ones per address **and** user name; 50 per user name from everywhere, successful ones count too; then answer 429 | [D][46] for 5.0.12; same change named for 4.1.19 [D][9] |
  | older (read in 5.0.10 and 4.1.17) | more than 5 failed ones per **user name**, no matter from where; a success clears the count | [D][92] |

  So on an older runtime five wrong tries by OTCenter lock that user name for the operator as well. On a new one, polling every 10 s with a new sign-in does the same. Keep the token (7 days), use an own account that no person uses, stop after one wrong password until a person changes it.
- A fixed token is possible: `adminAuth.tokens` as a list of `{token, user, scope}`. It never expires [D][47]. Found in the source, not in the user guide.
- Found while the driver was written, and copied by the simulator: `GET /flows` answers `null` when the runtime could not load its program, such as after a failed git operation. That is a fault and never an empty program. A token that has ended is not refused where `adminAuth` has a `default` user: the request goes on with the rights of a guest, so the driver compares who it is signed in as (`GET /settings`) instead of trusting a 200. `/flows/state` and `/diagnostics` exist from 3.0 on; a 404 there does not mean that the flows are stopped.
- Requests with an `Origin` that does not match the host get 403 when they write [D][48]. Our server sends no `Origin`; a gateway for browsers must pass the original host on.

### Live connection

WebSocket at `<httpAdminRoot>/comms`. With sign-in: send `{"auth":"<token>"}`, wait for `{"auth":"ok"}`, then `{"subscribe":"notification/#"}`. Without sign-in: send only `subscribe`. Answers come as lists of `{topic, data}`, with a heartbeat topic `hb` [D][49].

> **Danger: a wrong message here stops the plant's Node-RED.** On a runtime **without** `adminAuth`, one `{"auth": ...}` message ends the whole process, and with it every flow [D][91]. The faulty code was read in 4.0.9, 4.1.0, 4.1.17 and 5.0.8; it is not in 3.1.15 [D][92]. Fixed in 5.0.9 and 4.1.20 [D][9]. It also happens when somebody removes the sign-in while OTCenter still holds a token.
>
> Rules for the driver:
> 1. Use the live connection only with 5.0.9 or newer, or 4.1.20 or newer in the 4.x line. Otherwise poll.
> 2. Ask `GET /auth/login` before **every** connect and reconnect. If the answer is `{}`, never send `auth`.
> 3. The simulator ends itself when it gets `auth` without sign-in, so that a test fails if the driver ever does this.

- `notification/runtime-deploy` brings the new `rev` after each deploy, `notification/runtime-state` tells of missing node types. Both are kept and sent again to a new subscriber [D][45][50]. This gives "somebody changed the program" within seconds, without polling.
- `status/<node>` is the small text under a node, such as "connected".
- With `disableEditor: true` this connection does not exist [D][49]. Then poll.
- Allow-list: the client may send `subscribe`, and `auth` only under the rules above. **Nothing with `topic`**: that is passed on into the runtime without a check of rights [D][50].

### Health

There is no health address in the files that define the admin API [D][37][51]. The Docker image has its own check script [D][52], contents not read.

`/diagnostics` gives Node-RED, Node.js and system version, memory of process and computer, load, uptime, state of the flows, all modules with version, and settings partly as `SET`/`UNSET` [D][53]. The documentation names the right `settings.read`, the source `diagnostics.read` [D][54][37]; `read` covers both.

| Finding | From | Level |
|---|---|---|
| No sign-in | `/auth/login` is `{}` **and** `/settings` answers with a version | fault |
| Anybody may write | `/settings` without token shows an anonymous user with more than `read` | fault |
| Sign-in without encryption | address starts with `http` and is not this computer | warning |
| Version out of support | short table with the days, `LAST_DAYS` in `node_red/health.rs`; a hint 90 days before | warning |
| Flows stopped, or safe mode | `/flows/state` | warning, as with a PLC in STOP |
| Node types missing | own comparison | fault: the program does not run |
| Memory near the limit | `/diagnostics` | warning |
| `exec` nodes in the flows | flows | information |
| Not enough rights | 401 | `Protected`, not a fault |

**No serial number.** Neither `/settings` nor `/diagnostics` gives a unique id or the host name [D][39][53]. The "wrong device" check before a restore can rest only on address, certificate, modules and tab ids. Say so on the confirmation page.

### Files, passwords, history

In the user folder (`~/.node-red`):

| File | Contents | Where it goes |
|---|---|---|
| `flows.json` | the program | file store and git |
| `flows_cred.json` | passwords, AES-256-CTR, key = SHA-256 of the secret, no check value [D][55] | encrypted store, **never git** |
| `.config.runtime.json` | holds the generated key if no `credentialSecret` is set [D][55][56] | encrypted store, **never git** |
| `settings.js` | settings, password hashes, perhaps the secret in clear text | encrypted store |
| `package.json`, `.config.*.json` | modules, users, projects | file store |
| `context/` | saved values, only if switched on. By default values live in memory and are gone after a restart [D][57] | on request |
| `node_modules` | leave out, rebuild from `package.json` | no |

- **By API we get flows and module list, no passwords.** Password fields are only reported as "is set" [D][58]. Writing old flows back to the same runtime keeps the passwords of nodes that still exist and **removes those of nodes that do not** [D][55]. A node that was deleted and comes back needs its password typed again. Tell the user before.
- **A complete backup needs the files**, so the bridge on the device or SSH (see `iot-pinler-saglik.md`).
- `GET /flows` is newly written JSON, not the file byte for byte. Label it "read by API". Only the file from the bridge counts as the original.
- People write passwords into Function nodes and addresses. Our git history is not encrypted. Remove every `credentials` key and values of type `cred`, and warn when text looks like a password.
- **Projects** (Node-RED's own git) is off by default, needs git and `ssh-keygen`, one project at a time [D][29][59]. No public API is described. Leave it alone: if a project is active, show its name and read only.

### Readable difference

Our own code in `otc-formats`. Node-RED's editor uses a sensible rule that we follow: a node counts as moved only on the drawing if nothing but `x`, `y`, `w`, `h` differs [D][60]. This is our "file changed" against "logic changed".

- One text per tab and subflow, one for shared settings, one for modules. Nodes sorted by id, wires written with names, Function code as normal lines.
- Result in words: tab "Pump 2": `Function "limit"` changed, 2 lines; `mqtt out` added; 5 nodes only moved.
- A picture of the flow can be drawn with React Flow, which is already in `web`. Colours and shapes our own.

### One sign-in, one window

- `adminAuth.tokens` as a function with `tokenHeader: "x-..."` lets a gateway in front sign the user in on every request, also for the WebSocket [D][28][49][61]. So the browser needs no second password. Not tried [U].
- `httpAdminRoot` moves the editor to a sub-path; `editorTheme` sets title, colours, logo and hides menu entries [D][62]. Hiding is not protection.
- Node-RED sets no header against being shown in a foreign frame, as far as the files were read [D][51][63]. A frame would work technically.
- **The frame must not come from OTCenter's own address.** Nodes from third parties bring scripts into the editor. On the same address they could call OTCenter's API as the signed-in user. Our policy forbids frames today (`frame-ancestors 'none'`, `X-Frame-Options: DENY` in `web.rs`); keep it.
- A second port helps, but cookies are not separated by port [D][64]: the session cookie of OTCenter would be sent along. The gateway must remove it before Node-RED sees the request.
- **Open the editor in a new tab, not in a frame.** It is safer and there is more room.

### Building it into a program

`RED.init(server, settings)` puts Node-RED into another **Node.js** program. Then `uiHost`, `https` and `httpNodeAuth` have no effect [D][65]. OTCenter is Rust; this is not our way.

## 4. The four roles

Effort is relative, no days: nobody has built any of it here.

| Role | Effort | Risk | Benefit | Verdict |
|---|---|---|---|---|
| 1. Manage runtimes in the plant | medium: one driver, one writer, one reader for the difference, one simulator | low for reading, high for deploying | high: finds open editors, gives history that plants do not have | **yes, first** |
| 2. Local Node-RED beside OTCenter | medium to large: start and guard, gateway, account, updates, nodes | **high**: foreign code on the computer that holds all passwords | medium: glue between systems | later, optional |
| 3. ESP software in Node-RED | small for MQTT, large for firmware | high if a machine depends on it | small beyond existing tools | no; MQTT data only |
| 4. Own flow editor | form and rules: medium; flow editor: very large | medium: we become maker of a programming tool | good for form and rules | form first |

### Role 1: runtimes in the plant

Reality check: Node-RED is already offered on industrial devices that belong in our library, such as Siemens IoT2050, Pilz IndustrialPI and Revolution Pi [D][3][4][5]. So this is a service **on** a device: in the interface it appears under the Pi or PC, with text and no drawing of its own.

Deploying to one:

1. The existing gates of `MaintenancePermit`, plus the sentence "outputs can switch immediately".
2. Read and keep the present flows. Compare modules; missing ones stop the job.
3. List nodes that will need a password again.
4. `POST /flows` with `rev`. On 409 stop and show who changed what.
5. Read back: same `rev`, no missing types, state `start`, then watch `status/#` for a while. Only then "loaded and running".
6. Keep the old version one click away. Do **not** go back by ourselves: a second restart moves outputs again.

To many: one template with `${NAME}` for what differs per device. The placeholder must fill the whole field [D][66]; the values lie in the `environment` file on each device. One device after the other, stop at the first failure. This belongs in the second version.

Encryption: many runtimes answer only by plain HTTP. The better way is the bridge on the same computer, which talks to `127.0.0.1:1880` and reaches OTCenter by TLS.

### Role 2: a local Node-RED

What it would bring: ready nodes "OTCenter event", "device state" and "pins", all reading only. For example: temperature event to a message service.

What it demands, all of it:

1. **Own Windows account without access to the data folder.** `master.key` and the database lie there. A flow can read every file its account can read. Without this point do not build it.
2. `uiHost: "127.0.0.1"`, own user folder, own port behind a gateway in OTCenter with TLS.
3. **Two locks.** OTCenter's gateway checks the session on every request and WebSocket, and Node-RED has its own `adminAuth` with a token that only the gateway knows. FUXA relied on the outer lock alone [D][67]; its advisory does not say how it was passed [D][6].
4. Only the administrator role gets write access, see the rule in section 2. Others get `read` or nothing.
5. The nodes use an own account with the rights of a viewer. **No node that writes to a PLC.** Otherwise Node-RED would be the way around our `Writer`.
6. Installing packages switched off; `.tgz` import by the administrator only.
7. Memory limit, restart after a crash, version check, a file with hashes for offline installation.

On Windows OTCenter would have to run it as a second service; Node-RED's documentation offers none [D][20]. A user who has Node-RED already does not need role 2 at all: our nodes can be installed there.

### Role 3: software for ESP

| Way | Alive? | Logic runs where | Verdict |
|---|---|---|---|
| Logic in Node-RED, ESP only sends and obeys by MQTT | yes | **in the network** | data and convenience only |
| Node-RED MCU Edition: turns flows into firmware for ESP32, ESP8266, Pico | yes: last commit seen 2026-10-28 [D][68]; editor plug-in 1.6.0, 2026-06-10 [D][69] | on the ESP | **not for plants**: calls itself a proof of concept, several nodes do not check TLS certificates, no JSONata, every change is a new build [D][70]. LGPL-3.0 |
| ESPHome with Device Builder: forms for components and automations, YAML behind it | yes; since 2026.6.0 the dashboard inside the official Home Assistant add-on [D][71]; Apache-2.0 [D][72] | on the ESP | **the best existing visual way.** Take such devices in, link to the tool, do not copy it |
| Tasmota rules: three sets, kept in flash, run on the device [D][73]; Berry scripts only on ESP32 [D][74] | yes | on the ESP | read and back up the rules |
| OpenPLC Editor 4.4.1, 2026-12-11, GPL-3.0 [D][75]: ladder and other IEC 61131-3 languages; ESP32 and ESP8266 as targets [R][76] | yes | on the ESP | interesting for plant staff who know ladder. Runtime for boards is GPLv3 or paid [D][77]. Look at it before role 4 |

The task said Node-RED does not run on an ESP. That is right for Node-RED itself. The MCU Edition is a separate, small rebuild of the runtime; it is alive, but its author does not call it finished.

**What the machine does when the network fails**

| Failure | Logic in Node-RED | Logic on the ESP |
|---|---|---|
| Wi-Fi or broker gone | outputs stay as they are, nobody switches them off [U] | goes on, if the firmware is set up for it |
| ESPHome with standard settings | | **restarts every 15 minutes** without API client, MQTT or Wi-Fi, each with its own `reboot_timeout` [D][78][79][80]. Set to `0s` or choose on purpose; what outputs do during a restart is set per output |
| Node-RED crashes or is restarted | same as above, and values in memory are lost [D][57] | no effect |
| Somebody deploys in Node-RED | nodes restart, commands may be sent again | no effect |
| ESP is gone | the broker sends the "last will" message; the watcher knows, the ESP itself does nothing [D][79] | same |

Rules for the interface:
- An output that moves something has a safe state and a time limit **in the firmware**. When no command comes within that time, it goes there.
- Safety functions belong neither on an ESP nor in Node-RED. Show this sentence where outputs are configured.

### Role 4: own editor for the own firmware

The own firmware ("OTCenter node", see `iot-esp-derleme.md`) can take its behaviour as **data**, without a new build:

- **Step A, form:** pin, function, name, send interval, safe state, time limit. Checked against `iot-boards-esp.json`, so that forbidden pins cannot be chosen.
- **Step B, rule table:** at most about 16 rules of one kind: *if* input or limit, *and* input, *for* seconds, *then* output, *otherwise* safe state. Runs on the ESP, without loops, so that the running time has an upper bound.
- The settings are a signed document with version and hash. The node keeps the previous one and returns to it if it no longer reaches the server. History and difference are then the same as for all other devices.
- **Step C, flow editor:** React Flow gives boxes and lines, nothing else. Missing: order of execution, types, timers, simulation, live display, error texts, two languages, tests on the chip. That is a function block editor. OpenPLC and ESPHome exist. Only decide on it if users of step B run into its limits and those two do not fit.

## 5. FlowFuse and others

- **FlowFuse** 3.4.1, 2026-12-18 [D][81]. Apache-2.0, **except** `forge/ee`, which needs a paid subscription in production and may not be passed on [D][82][83]. In that folder: single sign-on, high availability, git connection, remote editor for devices, team broker, protected instances and more [D][84]. **Never copy from there**; looking at the interface is enough.
- Its device agent is Apache-2.0, 4.4.0 [D][85]. It runs a Node-RED that is **handed out by the platform**, asks every 60 s, and has a module store for devices without internet [D][86]. Whether it can take over an existing Node-RED is not said.
- Its snapshots hold flows, passwords, variables and packages, with a picture comparison and restore [D][87]. That is better than what we plan by API. Self-hosting runs on Docker or Kubernetes [D][88]; prices are not public [D][89].
- **nr-fleet-manager**, MIT: 0 stars, 10 commits, no release [D][90]. Too young.

What we do not promise: hosting many instances, high availability, tunnel to the editor over the internet, tested nodes, staged releases, support for Node-RED itself. If a runtime belongs to FlowFuse, OTCenter reads only: two managers would overwrite each other. How to recognise it still has to be found.

## 6. Architecture

```
 browser
   |  OTCenter sign-in, TLS
   v
+---------------- OTCenter (Rust) -----------------+
| driver "node-red"      reads only, allow-list    |
| writer "node-red"      POST /flows + rev, permit |
| otc-formats            difference per tab / node |
| otc-store              files, vault, git         |
| MQTT client            data, last will           |
| settings editor        form, rules (role 4)      |
+----+------------------+------------------+-------+
     | HTTPS            | TLS              | MQTT over TLS
     | (admin API)      | (bridge calls)   | + signed settings
     v                  v                  v
 Node-RED on        Raspberry Pi / IPC   ESP with OTCenter node
 a server           +--------------+     +--------------------+
                    | otc-bridge   |     | rules run HERE     |
                    |  | 127.0.0.1 |     | safe state HERE    |
                    |  v           |     +--------------------+
                    | Node-RED     |<--- MQTT data --- broker
                    +--------------+

 later, optional, off by default:
 OTCenter gateway (own port, removes cookie, adds token)
   --> local Node-RED, own account, 127.0.0.1 only
```

Three sentences: Node-RED runs on computers, OTCenter watches and secures it. Logic a machine needs runs on the ESP or the PLC. Node-RED receives data and does what may fail.

### First useful version

1. **Driver `node-red`**, reading only, options `root`, `tls`, account in the vault. Allow-list exactly as in section 3, with a test that everything else is blocked.
2. **Findings** of the table "Health", first of all the open editor. The check needs no password.
3. **History:** flows and modules by API, difference per tab and node, "only moved" kept apart from "logic changed".
4. **Restore to one runtime** with `rev`, permit and read-back.
5. **Guide** for the settings of section 2, in both languages.
6. **Simulator** in `otc-sim`: both sign-in limits (old and new), open and closed editor, 409, missing node type with state `start`, 401. For the second version also the live connection that dies on `auth` without sign-in.

Then evidence is at most `simulated`. Here we can do better than with a PLC: a real Node-RED runs on any PC. One allowed download (see below) and the driver can be tried against the real program instead of our own idea of it. Until then the interface says what was tried.

**Second version:** bridge on the Pi with full backup of the user folder; live connection; deploy to many. **Third:** form and rule table for the own ESP firmware. **Only on request:** local Node-RED.

### Leave out

- Node-RED inside the setup file of OTCenter, or switched on without being asked.
- The editor in a frame inside OTCenter.
- Installing or updating packages from a distance, starting and stopping flows, single-tab writing with `/flow/:id`.
- "Force" on a conflict; automatic return to an older flow.
- Nodes that write to PLCs. A node "run in OTCenter".
- Turning Node-RED flows into ESP firmware. An own flow editor.
- Steering the projects function; anything out of `forge/ee`.

## 7. Risks and open questions

1. **Who may deploy?** Today the engineer prepares restores. Deploying a flow means running commands on that computer. Proposal: administrator only, or a separate right per device. The owner decides.
2. Is Node-RED already in use in the plant, which versions, on which computers? This decides whether 4.x must work on the first day. Differences between 4.x and 5.x in these calls were not checked one by one.
3. Which ESP would switch outputs, and which only measure? Role 4 is needed for the first kind only.
4. No unique id of a runtime was found. Is a small file placed by the bridge acceptable?
5. `tokenHeader` was read in the present source. From which version it applies is not known. (The sign-in limit is settled, see section 3.)
6. Memory use of 5.x on a Pi Zero 2 W and Pi 3 with 512 MB and 1 GB: measure.
7. Gateway of role 2: whether the editor works without any sign-in page of its own must be tried.
8. AGPL-3.0 and Apache-2.0 in one process, and our nodes' licence: ask a lawyer if we ever link or bundle.
9. Dates of support are "subject to change" [D][7]. Keep them in a data file.

### Downloads a person would have to allow, only for trying against the real program

| File | Source | Size | Licence |
|---|---|---|---|
| `node-v24.24.0-win-x64.zip` | https://nodejs.org/dist/latest-v24.x/ | 38 MB | not opened today |
| npm package `node-red@5.0.12` with everything it needs | https://registry.npmjs.org/node-red | download size not found; more than 50 MB unpacked | Apache-2.0; dependencies have their own |

Nothing was downloaded. The first version can be built without them, against our own simulator.

## Sources

Read on 2026-12-29 unless marked [R]. `NR/` stands for `https://raw.githubusercontent.com/node-red/node-red/master/packages/node_modules/`.

1. https://nodered.org/docs/faq/node-versions
2. https://www.vulncheck.com/blog/exploitation-targeting-node-red (report of the finder)
3. https://cert-portal.siemens.com/productcert/html/ssa-834709.html (V1.2, 2026-11-10)
4. https://certvde.com/en/advisories/VDE-2025-045
5. https://www.cisa.gov/news-events/ics-advisories/icsa-25-121-01
6. https://db.gcve.eu/vuln/GHSA-v4p5-w6r3-2x4f (copy of the record) and https://github.com/frangoteam/FUXA/security/advisories/GHSA-v4p5-w6r3-2x4f
7. https://nodered.org/about/releases/
8. https://registry.npmjs.org/node-red/latest and https://api.github.com/repos/node-red/node-red/releases/latest
9. https://github.com/node-red/node-red/releases
10. https://raw.githubusercontent.com/node-red/node-red/master/CHANGELOG.md
11. https://nodered.org/blog/2026/06/09/version-5-0-released
12. https://raw.githubusercontent.com/nodejs/Release/main/schedule.json
13. https://api.github.com/repos/node-red/node-red/contents/
14. https://nodered.org/docs/telemetry
15. https://nodejs.org/dist/latest-v24.x/
16. https://registry.npmjs.org/ : `@node-red/editor-client/latest` 33,737,478 bytes; `@node-red/nodes/latest` 2,885,052; `@node-red/runtime/latest` 678,570; `@node-red/registry/latest` 159,147; `@node-red/editor-api/latest` 155,933; `npm/11.21.3` 12,305,084; `node-red/latest` 118,736
17. https://hub.docker.com/v2/repositories/nodered/node-red/tags?page_size=30
18. https://raw.githubusercontent.com/node-red/linux-installers/master/deb/update-nodejs-and-nodered
19. [R] search extracts of forum posts, among them https://discourse.nodered.org/t/node-red-ram-usage/13186 ; not opened
20. https://nodered.org/docs/getting-started/windows
21. https://nodejs.org/dist/latest-v22.x/
22. https://nodered.org/docs/getting-started/raspberrypi
23. https://www.raspberrypi.com/documentation/computers/os.html
24. https://www.apache.org/licenses/GPL-compatibility.html
25. https://www.apache.org/licenses/LICENSE-2.0
26. https://trademark-list.openjsf.org/ (list of 2022-02-14)
27. https://trademark-policy.openjsf.org/ (policy of 2021-01-12)
28. https://nodered.org/docs/user-guide/runtime/securing-node-red
29. NR/node-red/settings.js
30. https://raw.githubusercontent.com/node-red/node-red/master/SECURITY.md
31. https://nodejs.org/api/vm.html
32. [R] https://intel.aikido.dev/cve/AIKIDO-2026-11080
33. https://www.jpcert.or.jp/newsflash/2026111901.html
34. https://github.com/node-red/node-red/releases/tag/5.0.11
35. https://github.com/node-red/node-red/security/advisories
36. https://cveawg.mitre.org/api/cve/CVE-2026-71269
37. NR/@node-red/editor-api/lib/admin/index.js
38. https://nodered.org/docs/api/admin/oauth
39. NR/@node-red/runtime/lib/api/settings.js
40. https://nodered.org/docs/api/admin/methods/get/flows/ and https://nodered.org/docs/api/admin/methods/post/flows/
41. https://nodered.org/docs/api/admin/methods/put/flow/
42. https://nodered.org/docs/api/admin/methods/post/nodes/
43. NR/@node-red/runtime/lib/storage/index.js
44. https://nodered.org/docs/api/admin/methods/post/flows/ and NR/@node-red/runtime/lib/api/flows.js
45. NR/@node-red/runtime/lib/flows/index.js
46. NR/@node-red/editor-api/lib/auth/strategies.js
47. NR/@node-red/editor-api/lib/auth/tokens.js
48. NR/@node-red/editor-api/lib/auth/origin.js and NR/@node-red/editor-api/lib/auth/index.js
49. NR/@node-red/editor-api/lib/editor/comms.js
50. NR/@node-red/runtime/lib/api/comms.js
51. NR/@node-red/editor-api/lib/index.js
52. https://raw.githubusercontent.com/node-red/node-red-docker/master/.docker/Dockerfile.alpine
53. NR/@node-red/runtime/lib/api/diagnostics.js
54. https://nodered.org/docs/api/admin/methods/get/diagnostics
55. NR/@node-red/runtime/lib/nodes/credentials.js
56. NR/@node-red/runtime/lib/storage/localfilesystem/settings.js
57. https://nodered.org/docs/user-guide/context
58. https://nodered.org/docs/creating-nodes/credentials
59. https://nodered.org/docs/user-guide/projects/
60. NR/@node-red/editor-client/src/js/ui/diff.js
61. NR/@node-red/editor-api/lib/auth/users.js
62. https://nodered.org/docs/user-guide/runtime/configuration
63. NR/@node-red/editor-api/lib/util.js and NR/@node-red/editor-api/lib/editor/index.js
64. https://www.rfc-editor.org/rfc/rfc6265 , section 8.5
65. https://nodered.org/docs/user-guide/runtime/embedding
66. https://nodered.org/docs/user-guide/environment-variables
67. https://raw.githubusercontent.com/frangoteam/FUXA/master/server/integrations/node-red/index.js (present state: still no `adminAuth` inside, more checks outside)
68. https://api.github.com/repos/phoddie/node-red-mcu/commits?per_page=10
69. https://registry.npmjs.org/@ralphwetzel/node-red-mcu-plugin
70. https://github.com/phoddie/node-red-mcu
71. https://esphome.io/blog/2026/06/17/esphome-2026-6/ ("Visual component and automation builder"); the changelog page itself does not say it in the part that was read
72. https://github.com/esphome/device-builder
73. https://tasmota.github.io/docs/Rules/
74. https://tasmota.github.io/docs/Berry/
75. https://api.github.com/repos/Autonomy-Logic/openplc-editor and https://api.github.com/repos/Autonomy-Logic/openplc-editor/releases/latest
76. [R] search extract of https://edge.autonomylogic.com/docs/openplc-editor/hardware-configuration/board-selection ; the page itself could not be read
77. https://raw.githubusercontent.com/Autonomy-Logic/openplc-editor/main/README.md
78. https://esphome.io/components/api/
79. https://esphome.io/components/mqtt/
80. https://esphome.io/components/wifi/
81. https://api.github.com/repos/FlowFuse/flowfuse/releases/latest
82. https://raw.githubusercontent.com/FlowFuse/flowfuse/main/LICENSE
83. https://raw.githubusercontent.com/FlowFuse/flowfuse/main/forge/ee/LICENSE
84. https://api.github.com/repos/FlowFuse/flowfuse/contents/forge/ee/lib (folder names; what they do is our reading)
85. https://raw.githubusercontent.com/FlowFuse/device-agent/main/package.json
86. https://raw.githubusercontent.com/FlowFuse/device-agent/main/README.md
87. https://flowfuse.com/docs/user/snapshots/
88. https://flowfuse.com/docs/install/introduction/
89. https://flowfuse.com/pricing/
90. https://github.com/lotockii/nr-fleet-manager
91. https://github.com/node-red/node-red/pull/5988 , https://github.com/node-red/node-red/pull/6225 and https://github.com/node-red/node-red/issues/5986
92. Tagged source, `<tag>` = version: https://raw.githubusercontent.com/node-red/node-red/<tag>/packages/node_modules/@node-red/editor-api/lib/auth/strategies.js (5.0.10, 4.1.17) and `.../lib/editor/comms.js` (3.1.15, 4.0.9, 4.1.0, 4.1.17, 5.0.8)
