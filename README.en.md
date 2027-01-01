<h1 align="center">Top #1 open-source OT center: OTCenter</h1>

<p align="center">
  <a href="https://ubden.github.io/otcenter/demo/"><img src="docs/gorsel/kapak-en.svg" width="100%" alt="OTCenter: PLCs, HMIs and IoT devices side by side on a cabinet rail. The program of one of them is changed from outside and OTCenter saves the new version."></a>
</p>

<p align="center">
  <a href="https://ubden.github.io/otcenter/demo/"><b>Open the live demo</b></a> ·
  <a href="https://ubden.github.io/otcenter/">Project page</a> ·
  <a href="https://ubden.github.io/otcenter/kutuphane/">Device library</a> ·
  <a href="#installing">Installing</a> ·
  <a href="README.md">Türkçe</a>
</p>

<p align="center">
  <a href="LICENSE"><img alt="Licence: AGPL-3.0" src="https://img.shields.io/badge/licence-AGPL--3.0-2456C7"></a>
  <img alt="Status: in development" src="https://img.shields.io/badge/status-in%20development-B06A00">
  <img alt="1353 models" src="https://img.shields.io/badge/library-1353%20models-1C6B41">
  <img alt="Rust and React" src="https://img.shields.io/badge/Rust%20%2B%20React-one%20program-33424B">
  <img alt="Turkish and English" src="https://img.shields.io/badge/language-T%C3%BCrk%C3%A7e%20%7C%20English-33424B">
</p>

See, back up and manage the PLCs, HMIs, industrial PCs and IoT devices of your plant from one place. OTCenter runs on your own computer, needs no cloud, and its source is open.

> [!IMPORTANT]
> **OTCenter is in development.** So far it has only been tried against its own simulators, never on a real device. Do not use it on machines in production.
>
> "Top #1" is our own claim, not an independent ranking. It rests on the [comparison](#compared-with-similar-products) below: we found no other open-source product that offers these features together.

## Try it without installing

The [**demo**](https://ubden.github.io/otcenter/demo/) is the real interface of OTCenter and runs entirely in your browser. Change the program of a PLC in the virtual plant from outside and watch OTCenter notice it, or open the screen of a panel and press its button.

<p align="center"><a href="https://ubden.github.io/otcenter/demo/"><img src="docs/gorsel/tur-en.gif" width="100%" alt="A short walk through the demo: overview, floor plan, device page"></a></p>

## What does it do?

<table>
<tr>
<td width="58%"><img src="docs/gorsel/kutuphane-en.gif" alt="A model is chosen in the library and its drawing takes its place on the floor plan"></td>
<td>

### Choose the model, get its drawing

There is a drawing for each of the 1353 models, with its size, lamps and terminals. Put a device on the floor plan or in its area, and the lamps show the state read from the device.

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/inceleme-en.gif" alt="A PLC opens on the full screen; pressing the Ethernet socket and the supply terminal shows their details beside it"></td>
<td>

### See what every port is for

Open a device on the full screen and press a socket, a terminal or a lamp: what it is for, its voltage, which cable goes there, what to do when the lamp is lit. Beside the front there are the rear, the underside, the top and the sides. The document behind each statement is named beside it; what no document says is not guessed but left out.

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/gecmis-en.gif" alt="The difference between two versions of a program: first the tags, then the ladder rungs"></td>
<td>

### Know when a program has changed

Backups are kept as versions in a git history. When somebody changes a program with the maker's own software, OTCenter notices it by itself on many devices. It takes the new version from the device or from the project folder it watches, and for open formats such as L5X and SCL it shows the difference line by line.

[What works with which device?](#features-and-their-state)

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/ekran-en.gif" alt="The screen of an HMI panel is watched in the browser and then controlled"></td>
<td>

### The panel's screen in your browser

Connect to HMIs that support VNC. You only watch at first; taking control needs a permission of its own, and the session is recorded. If VNC is off, OTCenter explains how to switch it on for the models whose steps are known.

</td>
</tr>
<tr>
<td width="58%"><img src="docs/gorsel/pinler-en.gif" alt="The pins of an ESP32 board light up live on its drawing"></td>
<td>

### Inputs and outputs, live

The terminals of PLCs that support it and the pins of an ESP board or a Raspberry Pi light up on the drawing. OTCenter only reads and never changes an output.

</td>
</tr>
</table>

There is more: restoring an earlier version into the device, images of memory cards and computers, a second copy of all backups on a NAS, recipes and logs from panels, loading programs onto ESP boards over the network, managing Node-RED and Zigbee2MQTT, an audit log and roles. The state of each is listed [below](#features-and-their-state).

## Screens

<table>
<tr>
<td width="50%"><img src="docs/gorsel/ekran-fabrika-en.webp" alt="Devices on a floor plan"><br><sub>Plant: devices on the floor plan</sub></td>
<td width="50%"><img src="docs/gorsel/ekran-cihaz-en.webp" alt="The page of a device"><br><sub>Device: state, response time, identity</sub></td>
</tr>
<tr>
<td><img src="docs/gorsel/ekran-gecmis-en.webp" alt="Program history and difference"><br><sub>History: the difference between two versions</sub></td>
<td><img src="docs/gorsel/ekran-pinler-en.webp" alt="Live inputs and outputs"><br><sub>Inputs and outputs: live pins on the board</sub></td>
</tr>
<tr>
<td><img src="docs/gorsel/ekran-kutuphane-en.webp" alt="Device library"><br><sub>Library: a drawing for every model</sub></td>
<td><img src="docs/gorsel/ekran-panel-en.webp" alt="The screen of a panel"><br><sub>Screen: a panel in the browser, over VNC</sub></td>
</tr>
<tr>
<td><img src="docs/gorsel/ekran-inceleme-en.webp" alt="The underside of a panel and the contacts of the chosen socket"><br><sub>Inspection: the underside of a panel and the contacts of a socket</sub></td>
<td><img src="docs/gorsel/ekran-arama-en.webp" alt="List of the devices found in the network"><br><sub>Find in the network: devices are listed with make and model</sub></td>
</tr>
</table>

## Brand library

41 makers, 266 product families, 1353 models. The size of 1167 models was confirmed from a document, the others are marked as approximate. Click a card to open all drawings of that maker.

<!-- brands:start -->
<table>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=siemens"><img width="420" src="docs/gorsel/marka-siemens.svg" alt="Siemens"></a><br><sub><b>Siemens</b> · 174 models, 29 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=mitsubishi"><img width="420" src="docs/gorsel/marka-mitsubishi.svg" alt="Mitsubishi Electric"></a><br><sub><b>Mitsubishi Electric</b> · 151 models, 15 families</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=omron"><img width="420" src="docs/gorsel/marka-omron.svg" alt="Omron"></a><br><sub><b>Omron</b> · 168 models, 20 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=rockwell"><img width="420" src="docs/gorsel/marka-rockwell.svg" alt="Rockwell Automation"></a><br><sub><b>Rockwell Automation</b> · 124 models, 15 families</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=schneider"><img width="420" src="docs/gorsel/marka-schneider.svg" alt="Schneider Electric"></a><br><sub><b>Schneider Electric</b> · 110 models, 18 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=abb"><img width="420" src="docs/gorsel/marka-abb.svg" alt="ABB"></a><br><sub><b>ABB</b> · 67 models, 8 families</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=delta"><img width="420" src="docs/gorsel/marka-delta.svg" alt="Delta Electronics"></a><br><sub><b>Delta Electronics</b> · 172 models, 34 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=weintek"><img width="420" src="docs/gorsel/marka-weintek.svg" alt="Weintek"></a><br><sub><b>Weintek</b> · 53 models, 10 families</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=ls"><img width="420" src="docs/gorsel/marka-ls.svg" alt="LS ELECTRIC"></a><br><sub><b>LS ELECTRIC</b> · 83 models, 12 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=fatek"><img width="420" src="docs/gorsel/marka-fatek.svg" alt="FATEK Automation"></a><br><sub><b>FATEK Automation</b> · 38 models, 5 families</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=raspberry-pi"><img width="420" src="docs/gorsel/marka-raspberry-pi.svg" alt="Raspberry Pi"></a><br><sub><b>Raspberry Pi</b> · 37 models, 11 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=espressif"><img width="420" src="docs/gorsel/marka-espressif.svg" alt="Espressif"></a><br><sub><b>Espressif</b> · 16 models, 11 families</sub></td>
</tr>
<tr>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=shelly"><img width="420" src="docs/gorsel/marka-shelly.svg" alt="Shelly"></a><br><sub><b>Shelly</b> · 33 models, 7 families</sub></td>
<td width="50%"><a href="https://ubden.github.io/otcenter/kutuphane/?marka=sonoff"><img width="420" src="docs/gorsel/marka-sonoff.svg" alt="SONOFF"></a><br><sub><b>SONOFF</b> · 23 models, 13 families</sub></td>
</tr>
</table>

**Also:** [Adafruit](https://ubden.github.io/otcenter/kutuphane/?marka=adafruit), [Ai-Thinker](https://ubden.github.io/otcenter/kutuphane/?marka=ai-thinker), [Aqara](https://ubden.github.io/otcenter/kutuphane/?marka=aqara), [Arduino](https://ubden.github.io/otcenter/kutuphane/?marka=arduino), [Athom](https://ubden.github.io/otcenter/kutuphane/?marka=athom), [DOIT](https://ubden.github.io/otcenter/kutuphane/?marka=doit), [dresden elektronik](https://ubden.github.io/otcenter/kutuphane/?marka=dresden-elektronik), [IKEA](https://ubden.github.io/otcenter/kutuphane/?marka=ikea), [Industrial Shields](https://ubden.github.io/otcenter/kutuphane/?marka=industrial-shields), [KinCony](https://ubden.github.io/otcenter/kutuphane/?marka=kincony), [KUNBUS](https://ubden.github.io/otcenter/kutuphane/?marka=kunbus), [LilyGO](https://ubden.github.io/otcenter/kutuphane/?marka=lilygo), [LOLIN (WEMOS)](https://ubden.github.io/otcenter/kutuphane/?marka=lolin), [M5Stack](https://ubden.github.io/otcenter/kutuphane/?marka=m5stack), [Nabu Casa](https://ubden.github.io/otcenter/kutuphane/?marka=nabu-casa), [Node-RED](https://ubden.github.io/otcenter/kutuphane/?marka=openjs), [NodeMCU](https://ubden.github.io/otcenter/kutuphane/?marka=nodemcu), [NORVI](https://ubden.github.io/otcenter/kutuphane/?marka=norvi), [NOUS](https://ubden.github.io/otcenter/kutuphane/?marka=nous), [Olimex](https://ubden.github.io/otcenter/kutuphane/?marka=olimex), [OnLogic](https://ubden.github.io/otcenter/kutuphane/?marka=onlogic), [Seeed Studio](https://ubden.github.io/otcenter/kutuphane/?marka=seeed), [Sfera Labs](https://ubden.github.io/otcenter/kutuphane/?marka=sfera-labs), [SMLIGHT](https://ubden.github.io/otcenter/kutuphane/?marka=smlight), [Waveshare](https://ubden.github.io/otcenter/kutuphane/?marka=waveshare), [Wireless-Tag](https://ubden.github.io/otcenter/kutuphane/?marka=wireless-tag), [Zigbee2MQTT](https://ubden.github.io/otcenter/kutuphane/?marka=zigbee2mqtt).
<!-- brands:end -->

## Compared with similar products

<p align="center"><img src="docs/gorsel/karsilastirma-en.svg" width="100%" alt="Features of OTCenter compared with similar products. The same facts follow as a table."></p>

The answers for OTCenter rest on trials with our own simulators, and with stand-ins for the makers' programs and for memory cards. For the other products we looked at the public pages we could read; ❔ does not mean "no".

<!-- compare:start -->
<details>
<summary><b>Table and sources</b></summary>

| Feature | **OTCenter** | OTserver | octoplant | AssetCentre | Copia | SDA | OTbase |
|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Open source | ✅ | [✅](https://github.com/OTserverOtter/OTserver) | [❌](https://amdt.com/wp-content/uploads/2026/09/GT_EN_AMDT_62026.pdf) | [❌](https://www.rockwellautomation.com/en-us/company/about-us/legal-notices/software-cloud-services-agreement.html) | [❌](https://copia.io/terms-of-service/) | [❌](https://www.softwaredefinedautomation.io/terms-and-conditions/) | [❌](https://otbase.com/products/otbase-enterprise/) |
| Free of charge | ✅ | [✅](https://github.com/OTserverOtter/OTserver/blob/main/LICENCE.md) | [❌](https://octoplant.com/pricing/) | [❌](https://literature.rockwellautomation.com/idc/groups/literature/documents/sg/ftalk-sg004_-en-p.pdf) | [❌](https://docs.copia.io/docs/git-based-source-control/administration/organizations-and-billing.md) | [❌](https://www.softwaredefinedautomation.io/pricing/) | [🟡](https://otbase.com/download-now/) |
| Runs without a cloud | ✅ | [✅](https://www.otserver.org/docs/configuration/docker-deployment/) | [✅](https://amdt.com/resources/backup-for-manufacturing-a-service-for-all-global-bosch-locations/) | [✅](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [🟡](https://docs.copia.io/self-hosted-docs/getting-started/before-you-get-started.md) | [✅](https://www.softwaredefinedautomation.io/service/compliance/) | [✅](https://otbase.com/products/otbase-enterprise/) |
| Installs from one file | 🟡 | [❌](https://www.otserver.org/docs/configuration/docker-deployment/) | [❔](https://www.joltek.com/technologies/amdt/octoplant/architecture) | [❌](https://literature.rockwellautomation.com/idc/groups/literature/documents/in/ftac-in005_-en-e.pdf) | [🟡](https://docs.copia.io/self-hosted-docs/copia-web-app/self-hosted-bootstrap-pre-requisites) | [🟡](https://docs.eu1.sdaconsole.io/core-concepts-and-features/sda-gateway/step-2-gateway-installation) | [❌](https://otbase.com/products/otbase-enterprise/) |
| Scheduled backup from the device | ✅ | [❌](https://www.otserver.org/protocols/s7/) | [✅](https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/) | [✅](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [✅](https://docs.copia.io/docs/devicelink/jobs/creating-jobs.md) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-actions) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Version history of programs | ✅ | [🟡](https://github.com/OTserverOtter/OTserver/blob/main/src/collections/AuditLogs.ts) | [✅](https://amdt.com/about-octoplant/) | [✅](https://www.rockwellautomation.com/en-pl/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/archive/ftac-archive-faq.html) | [✅](https://docs.copia.io/docs/git-based-source-control/basic/making-changes/saving-changes.md) | [✅](https://www.softwaredefinedautomation.io/service/version-control/) | [🟡](https://otbase.com/features/ot-configuration-management/) |
| History kept in git | ✅ | [❌](https://github.com/OTserverOtter/OTserver/blob/main/src/collections/AuditLogs.ts) | [❌](https://www.joltek.com/technologies/automation-change-management/plc-version-control-software-comparison) | [❌](https://www.joltek.com/blog/factorytalk-assetcentre) | [✅](https://docs.copia.io/docs/support/faqs/git-based-source-control.md) | [🟡](https://www.softwaredefinedautomation.io/faq-integration/) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Difference between two versions | ✅ | [❔](https://www.otserver.org/features/) | [✅](https://octoplant.com/octoplant/) | [✅](https://www.joltek.com/blog/factorytalk-assetcentre) | [✅](https://docs.copia.io/docs/overview/supported-vendors-and-device-types) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/projects/project-view-and-compare) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Noticing changes made outside | ✅ | [🟡](https://github.com/OTserverOtter/OTserver/blob/main/src/domain/assetNotifications.ts) | [✅](https://amdt.com/about-octoplant/) | [✅](https://www.rockwellautomation.com/en-us/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/schedules.html) | [✅](https://docs.copia.io/docs/devicelink/administration/notifications.md) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/devices/device-backups) | [✅](https://otbase.com/features/ot-configuration-management/) |
| Writing back to the device | ✅ | [❌](https://github.com/OTserverOtter/OTserver-otter) | [✅](https://octoplant.com/solutions/plc-scada-hmi-backup-version-control-recovery/) | [🟡](https://literature.rockwellautomation.com/idc/groups/literature/documents/um/secure-um001_-en-p.pdf) | [🟡](https://help.copia.io/knowledge/can-devicelink-deploy-code-to-devices) | [✅](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-supported-vendors/) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Images of disks or memory cards | ✅ | [❔](https://www.otserver.org/features/) | [✅](https://amdt.com/resources/drive-recovery-in-a-silicon-wafer-manufacturing-facility/) | [❔](https://www.rockwellautomation.com/en-fi/docs/factorytalk-assetcentre/16-00-00/ftacmainen-ditamap/welcome-to-factorytalk-assetcentre/ftac-disaster-recov-capability/remote-comp-disaster-recov.html) | [❔](https://www.acronis.com/en/integrations/copia-automation.md) | [❔](https://docs.eu1.sdaconsole.io/core-concepts-and-features/pipelines/pipeline-actions) | [❔](https://otbase.com/features/ot-configuration-management/) |
| Panel screen in the browser (VNC) | ✅ | [❔](https://www.otserver.org/features/) | [❔](https://octoplant.com/octoplant/) | [❔](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=64737) | [❔](https://docs.copia.io/docs/llms.txt) | [❔](https://docs.eu1.sdaconsole.io/platform-overview/architecture/sda-connectivity-service/) | [❔](https://otbase.com/features/ot-asset-inventory/) |
| Placement on a floor plan | ✅ | [❔](https://www.otserver.org/features/) | [❔](https://octoplant.com/solutions/asset-management/) | [❔](https://www.rockwellautomation.com/en-fi/docs/factorytalk-assetcentre/16-00-00/assetcentrewebhelp-ditamap/welcome-to--ftasc--web-client/assets.html) | [❔](https://docs.copia.io/docs/devicelink/dashboard.md) | [🟡](https://docs.eu1.sdaconsole.io/introduction/release-notes/release-notes-Q2_2026) | [✅](https://otbase.com/) |
| A drawing for each model | ✅ | [❔](https://www.otserver.org/docs/inventory-structure/device-catalog/) | [❔](https://octoplant.com/solutions/asset-management/) | [❔](https://www.rockwellautomation.com/en-fi/docs/factorytalk-assetcentre/16-00-00/assetcentrewebhelp-ditamap/welcome-to--ftasc--web-client/assets.html) | [❔](https://docs.copia.io/docs/devicelink/projects-and-devices.md) | [❔](https://docs.eu1.sdaconsole.io/core-concepts-and-features/devices/) | [🟡](https://support.langner.com/hc/en-us/articles/360022392971-Device-profiles) |
| Live inputs and outputs | ✅ | [❌](https://www.otserver.org/protocols/modbus-tcp/) | [❔](https://octoplant.com/solutions/asset-management/) | [❔](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=64737) | [❔](https://docs.copia.io/docs/devicelink/projects-and-devices.md) | [🟡](https://www.softwaredefinedautomation.io/resources/news/software-defined-automation-launches-five-new-platform-capabilities-at-automate-2026/) | [❔](https://otbase.com/features/ot-asset-inventory/) |
| ESP, Raspberry Pi, MQTT, Zigbee | ✅ | [🟡](https://www.otserver.org/scanner/) | [🟡](https://octoplant.com/octoplant/) | [🟡](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [❔](https://docs.copia.io/docs/overview/supported-vendors-and-device-types) | [❔](https://docs.eu1.sdaconsole.io/core-concepts-and-features/sda-gateway/) | [🟡](https://otbase.com/features/ot-asset-discovery/) |
| Connects to Delta, FATEK, LS, Weintek | ✅ | [🟡](https://github.com/OTserverOtter/OTserver-metadata/blob/main/data/ot-manufacturers.json) | [❔](https://www.joltek.com/technologies/amdt/supported-devices) | [❔](https://compatibility.rockwellautomation.com/GeneratedReleaseNote.aspx?v1=66127) | [❔](https://copia.io/solutions/vendor/) | [❔](https://docs.eu1.sdaconsole.io/getting-started/supported-automation-vendors) | [❔](https://otbase.com/features/ot-asset-discovery/) |
| Used in real plants | ❌ | [❔](https://www.otserver.org/) | [✅](https://amdt.com/resources/thyssenkrupp-presta-ag/) | [✅](https://www.rockwellautomation.com/en-us/company/news/case-studies/auto-tier-asset-control.html) | [✅](https://copia.io/resources/amazon-uses-copia-to-connect-1000-plcs/) | [✅](https://www.softwaredefinedautomation.io/our-customers/grass-improves-plc-management-with-software-defined-automation-version-control/) | [🟡](https://otbase.com/company/) |
| Support contract from the maker | ❌ | [🟡](https://www.otserver.org/enterprise/) | [✅](https://amdt.com/service-and-support/) | [✅](https://literature.rockwellautomation.com/idc/groups/literature/documents/sg/ftalk-sg004_-en-p.pdf) | [✅](https://copia.io/terms-of-service/) | [✅](https://www.softwaredefinedautomation.io/exhibit-a/) | [✅](https://otbase.com/products/otbase-enterprise/) |

✅ yes · 🟡 limited · ❌ no · ❔ not found in public documents. A mark links to the source that was read.

</details>
<!-- compare:end -->

## Features and their state

<details>
<summary><b>All features</b></summary>

| | State |
|---|---|
| Device inventory, areas, placement on a floor plan | Works |
| Library with a drawing for each model | 266 product families, 1353 models |
| Full-screen inspection: sockets, terminals, voltage and current, cables, lamps and fault codes | 10028 connections of 1307 models taken from documents; sides other than the front are schematic |
| Searching the network for devices: make, model and connecting with a click over the recommended protocol | Tried on simulators; how each make is found (in Turkish): [kesif.md](docs/protokol/kesif.md) |
| Finding devices on an MQTT broker and adding them together | ESP, ESPHome, Tasmota and Zigbee |
| Live health checks, event log | With the drivers below |
| Live inputs and outputs (PLC terminals, pins of ESP boards and Raspberry Pi) | With the drivers below |
| Program history (git), noticing changes made outside | From the device, with the maker's program, or by watching the project folder |
| Restoring an earlier version into the device: save first, then write, then compare | Siemens Web API, Schneider M241/M251/M262, Node-RED; only tried on simulators |
| Starting the maker's program on an engineering computer (read, load, convert a project to text) | Tried with the real bridge and a stand-in for the maker's program; the ready scripts have not been run with the makers' software yet |
| Loading a program onto an ESP board over the network | Only tried with a virtual board |
| Taking and writing back images of memory cards and removed disks | Works, not tried with a real card |
| Image of a running Windows or Linux computer, made by an imaging program that you set up on it | Tried with the real bridge and a stand-in program; that program's own tools restore the image |
| Copy of the backups on a second disk or a NAS, getting back one file or the whole installation | Works, not tried with a real NAS |
| Collecting recipes and log files from panels (Weintek, GOT2000, DOP-100) | Only tried with a virtual panel |
| Windows service and a window of its own | Works, tried on Windows Server 2022 |
| Setup file for Windows | Works, tried on Windows Server 2022; not signed |
| Packages for Linux (.deb, .rpm, .tar.gz) and Mac (.pkg) | [Prepared](docs/kurulum-linux-mac.md) (guide in Turkish); GitHub tries them with the demo plant after every change, on Ubuntu 24.04, macOS 15 and in a container with AlmaLinux 9; not tried on other distributions, and nobody has used them on a computer of their own yet |
| winget and Microsoft Store | Files are ready, to be sent once the first release is published |
| Checking GitHub for a new version and installing it by itself if wanted | Tried from end to end with our own test server; there is no published version yet |
| Copy in the cloud | Planned |
| Watching and controlling screens by VNC | Only tried with a virtual panel; the steps to switch VNC on are shown for models where they are known |

</details>

<details>
<summary><b>Drivers: what works with which device</b></summary>

| Connection | Health | Live I/O | Fetching the program | Noticing changes | Restoring into the device |
|---|---|---|---|---|---|
| Siemens S7-300/400 | yes | yes | yes | yes | – |
| Siemens S7-1500, S7-1200 G2 (Web API) | yes | – | while the CPU is in STOP; S7-1500 from V4.2 also while it runs, if you allow it | from V4.2 | complete backup, while the CPU is in STOP |
| Mitsubishi MELSEC (SLMP) | yes | yes | – | hint; not on FX5 | – |
| Omron (FINS) | yes | yes | CS, CJ, CP1L and CP1H | yes | – |
| FATEK | yes | yes | – | – | – |
| LS ELECTRIC (FEnet) | yes | yes | – | hint | – |
| Rockwell (EtherNet/IP) | yes | – | – | hint | – |
| Schneider M340 (UMAS) | reachable | – | – | hint | – |
| Schneider M221 (Modbus TCP) | yes | – | – | yes | – |
| Schneider M241, M251, M262 (Modbus TCP) | yes | – | – | hint | – |
| Delta DVP ES2, EX2, SS2, SA2, SX2, SE (Modbus TCP) | yes | yes | – | hint | – |
| Schneider M241, M251, M262 (FTP, FTPS) | reachable | – | compiled program and settings | yes | program; takes effect when you restart it |
| Omron NJ, NX (FTP) | reachable | – | a backup that is ready on the SD card | new backups | – |
| Weintek panel (if the project has a MODBUS server) | yes | – | – | hint | – |
| Modbus TCP | reachable | yes | – | – | – |
| ESP board (MQTT) | yes | yes | – | yes | new programs are loaded |
| ESPHome | yes | yes | – | hint | – |
| Tasmota | yes | yes | – | – | – |
| Shelly | yes | yes | yes | yes | – |
| Zigbee devices (Zigbee2MQTT) | yes | yes | – | – | – |
| Zigbee2MQTT installation | yes | – | its backup, if allowed | hint | – |
| Raspberry Pi and Linux (SSH) | yes | yes | yes | yes | – |
| Node-RED | yes | – | flows | yes | flows |

A "hint" shows that the program may have changed, it does not prove it.

Two connections are used together for devices that tell their state one way and give their program another way. Where the table says "–", the maker's own program on an engineering computer can step in: OTCenter starts it through the bridge, and it reads or loads the device ([engineering computer](docs/muhendislik-bilgisayari.md), in Turkish; [scripts](engineering/README.md)). Without that, the history is kept by adding the project file or by watching the engineering folder.

Every ability carries an evidence label: *unverified*, *documented*, *tried in the simulator* or *verified in the field*. At present nothing is verified in the field.

</details>

## Installing

The first version is not published yet. Once it is, the files for Windows, Linux and Mac will be on the [project page](https://ubden.github.io/otcenter/#indir) and on [GitHub](https://github.com/ubden/otcenter/releases). The steps, in Turkish: [Windows](docs/kurulum.md), [Linux and Mac](docs/kurulum-linux-mac.md).

## Running it from source

You need [Rust](https://rustup.rs) 1.91 or later, [Node.js](https://nodejs.org) 22.12 or later and [pnpm](https://pnpm.io).

```
cd web
pnpm install
pnpm build
cd ..
cargo run --release -p otc-server
```

Open <http://127.0.0.1:8470> in a browser. The first setup takes five short steps; with "Demo plant" at the end you can try everything with virtual devices.

The data is in `%ProgramData%\OTCenter` on Windows, `/var/lib/otcenter` on Linux and `/Library/Application Support/OTCenter` on a Mac. Use `--data <folder>` for another place. If the administrator's password is lost: `otcenter reset-password <user>`, from an administrator prompt when OTCenter is installed as a service. To come back from a second copy, use the link on the first setup page or `otcenter restore`.

### Watching projects on an engineering computer

Switch on Settings > Network access, then add the computer under Bridges. Run the command that is shown on that computer:

```
otcenter-bridge pair <code> --allow "C:\Projects"
otcenter-bridge run
```

The same bridge can start the maker's program that is installed there: [scripts](engineering/README.md).

## Safety principles

- Monitoring only sends read commands. It is fixed which commands each driver may send, and no other command reaches the network.
- OTCenter writes into a device in only two jobs: loading a program onto an ESP board and restoring an earlier version. Both ask for the name of the device and for the word that the machine is safe, and save what is there first.
- A person can also press the buttons of a panel over VNC. That needs a permission of its own and a reason, one person at a time can do it, and it goes into the audit log.
- Passwords and read protection are never bypassed; the result is shown as "protected".
- At first the server can only be opened on the computer it runs on. When an administrator allows network access, the connection is encrypted with TLS.
- Device passwords are stored encrypted, and the actions of users go into a chained audit log.

## Documents

They are written in Turkish: [installation](docs/kurulum.md), [engineering computer](docs/muhendislik-bilgisayari.md), [updates](docs/guncelleme.md), [architecture](docs/mimari.md), [extending the device library](library/README.md), [first trial on a real device](docs/saha-testi.md), [research notes](docs/arastirma).

## Licence

[AGPL-3.0-or-later](LICENSE). Made by Ubden® · [www.ubden.com](https://www.ubden.com) · support@ubden.com

Product names, brand names and logos belong to their owners and are used only to say which devices are supported. They do not mean any connection with or approval by the makers. The logos are from [Simple Icons](https://simpleicons.org). The device drawings were made from scratch for this project and contain no photos and no logos.
