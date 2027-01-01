# Microsoft Store page, English

What goes into the fields under **Store listings > English (United States)**, in the order of Partner Center. Copy only what stands between the lines with three marks. After a change run `node installer/store/check.mjs --write`: it counts again and says what is too long.

The product name is **OTCenter**. The pictures are in `gorsel`: `logo-1x1.png` for the 1:1 box art and `poster-2x3-en.png` for the 2:3 poster. Screenshots are described at the end.

## Description

Limit: 10000 characters. Now: 3000.

```text
OTCenter shows the PLCs, operator panels, industrial computers and IoT boards of a plant in one place, watches their state and keeps the versions of their programs. It runs on a computer of your own, as a Windows service that comes with it.

STATE OF THE PROJECT
OTCenter is in development. So far it was tried only with its own simulators, never with a real device. Do not use it on machines in production. A demo plant with virtual devices comes with it, so you can look around without connecting anything.

SEE THE PLANT
• Put your devices on a floor plan or in areas. The library has 1353 models of 266 product families, each with a drawing.
• The lamps on a drawing show the state of the device. Faults, warnings and lost connections are kept as events.
• The terminals of a PLC and the pins of a board light up live. OTCenter only reads them and never changes an output.

KNOW WHEN A PROGRAM HAS CHANGED
• OTCenter takes the program from devices that allow it and keeps each version it has taken.
• When somebody changes a program with the software of the maker, OTCenter can notice it and show the difference to the version before.
• Many devices do not give their program over the network. For these you add the project files, or let OTCenter watch the folder on the engineering computer.
• An engineer can load a stored program over the network onto an ESP board that uses the library of OTCenter. So far this was tried only with a virtual board. It can also restore an earlier version into some controllers, once an engineer has confirmed that the machine is safe. That was tried only with simulators.

WORK WITH PANELS AND CARDS
• Watch the screen of an operator panel over VNC. Taking control needs a permission of its own and is recorded.
• Make an image of a memory card and write it back.
• Collect recipes and log files from some panels.

KEEP THE BACKUPS SAFE
• Keep a second copy of all backups on another disk or a NAS, and get back one file or the whole installation from it.

CONNECTIONS
Drivers are written for S7, SLMP, FINS, FEnet, EtherNet/IP, Modbus TCP, FTP, SSH, MQTT and others. What a device gives differs: some give their program and live values, others only their state. The program shows this for each model, together with how far it was checked.

YOUR DATA
Your data stays on your own computers. There is no cloud, no advertising and no account to open with us. Once a day OTCenter asks GitHub whether there is a newer version; this can be switched off in the settings. Passwords and read protection of devices are never bypassed.

WHAT IS INSTALLED
The installation needs administrator rights and adds two Windows services. One is the server, which watches the devices also when nobody is signed in. The other one works with memory cards and updates, and runs only when it is needed. At first OTCenter can be opened only on the same computer; an administrator can allow other computers.

OTCenter is free and its source is open, under the AGPL-3.0-or-later licence.
```

## What's new in this version

Limit: 1500 characters. Now: 0.

Stays empty at the first submission. Later: the lines of `docs/surumler/<version>.en.md`.

```text
```

## Product features

Limit: 20 lines of 200 characters. Now: 13 lines, the longest has 71.

One line for each field.

```text
PLCs, operator panels, industrial computers and IoT boards in one place
Devices on a floor plan, with a drawing for each of 1353 models
State of the devices, with faults and warnings as events
Live inputs and outputs, only read and never changed
Versions of the programs of devices that allow reading them
The difference between two versions of a program
Loading a stored program onto ESP boards, only with engineer rights
Screens of operator panels over VNC, control only with permission
Images of memory cards, taken and written back
A second copy of the backups on another disk or a NAS
Roles for users and a record of who did what
A demo plant with virtual devices, for trying it without any hardware
Runs on your own computer, without a cloud
```

## Short description

Limit: 270 characters. Now: 232.

```text
Watches the PLCs, operator panels, industrial computers and IoT boards of a plant and keeps the versions of their programs. Runs on your own computer. In development: so far tried only with its own simulators, not with real devices.
```

## Minimum system requirements

Limit: 11 lines of 200 characters. Now: 4 lines, the longest has 53.

Under **Additional system requirements**, one line for each field.

```text
Windows 10 or later, 64 bit (x64)
Administrator rights for the installation
1 GB of free disk space, and room for your backups
A network connection to the devices you want to watch
```

## Recommended system requirements

Limit: 11 lines of 200 characters. Now: 3 lines, the longest has 100.

```text
Microsoft Edge WebView2 Runtime for the window of OTCenter; without it OTCenter opens in the browser
A second disk or a NAS for the second copy of the backups
A computer that is always on, so that the devices are watched all the time
```

## Search terms

Limit: 7 lines of 40 characters. Now: 7 lines, the longest has 23.

One line for each field. No names of makers: the Store does not allow the names of other products here (policy 10.1.3).

```text
PLC backup
PLC monitoring
HMI remote screen
industrial automation
OT asset management
IoT device monitoring
program version history
```

## Copyright and trademark info

Limit: 200 characters. Now: 154.

```text
© 2026 Ubden®. Product and brand names belong to their owners and only say which devices are meant. No connection with the makers and no approval by them.
```

## Applicable license terms

Limit: 10000 characters. Now: 605.

```text
OTCenter is free software under the GNU Affero General Public License, version 3 or, at your choice, any later version (AGPL-3.0-or-later). You may use it, study it, change it and pass it on under the terms of that licence. It comes without any warranty, as far as the law allows.

The licence: https://www.gnu.org/licenses/agpl-3.0.html
The source code: https://github.com/ubden/otcenter

After the installation the licence is in C:\Program Files\OTCenter as LICENSE.txt. The licences of the libraries that OTCenter uses are in the same folder, in THIRD-PARTY-LICENSES.txt and RUST-LIBRARY-LICENSES.html.
```

## Developed by

Limit: 255 characters. Now: 6.

```text
Ubden®
```

## Screenshot captions

Limit: 10 lines of 200 characters. Now: 6 lines, the longest has 74.

At least one picture is needed, four or more are better, ten at most: PNG, 1920 x 1080 is safe. They have to come from the published program, with the interface in English and the demo plant open. One caption for each picture, in this order: Plant, page of a device, Program history, Inputs / outputs, Library, Screen.

```text
The devices of the demo plant on a floor plan. The lamps show their state.
The page of one device: state, response time and identity.
Program history: the difference between two versions of a program.
The inputs and outputs of a device, live on its drawing.
The library: a drawing for each model.
The screen of an operator panel, watched over VNC.
```
