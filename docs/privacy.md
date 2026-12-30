# Privacy statement of OTCenter

30 December 2026, for version 0.1.0. [Türkçe](gizlilik.md)

This statement is about the program OTCenter for Windows. It is made by Ubden®, [www.ubden.com](https://www.ubden.com), support@ubden.com. It was written from the source code, which is [open](https://github.com/ubden/otcenter).

## In short

- OTCenter runs on your own computer and keeps its data there. We have no server that it reports to, and we receive nothing from it.
- By itself OTCenter makes one request to the internet: about once a day it asks GitHub whether there is a newer version. You can switch this off.
- The window of OTCenter uses Microsoft Edge WebView2, a part of Windows made by Microsoft. It can send data to Microsoft, see below.
- There is no advertising, no usage statistics and no sale of data.

## What leaves the computer by itself

### The question for a new version

The server asks `api.github.com` 2 to 10 minutes after its start and then about once a day. The request holds the name and the version of the program ("OTCenter/0.1.0") and a mark that GitHub gave with its last answer, so that nothing is sent twice. It holds no name, no data about your plant or devices, and no number that identifies the installation. As with every request on the internet, GitHub sees the IP address it comes from. What GitHub does with that is in the [privacy statement of GitHub](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

When there is a newer version, OTCenter also fetches a small signed description of it from GitHub. The new version itself is fetched only when an administrator asks for it or has switched on automatic installation, which is off at first; right before such an installation GitHub is asked once more. The button **Check now** sends the same request. For the encrypted connection Windows may ask the issuer of the certificate whether it is still valid.

To switch it off: **Settings > About**.

### The window of OTCenter

The window shows the interface with the Microsoft Edge WebView2 Runtime. OTCenter includes Microsoft Defender SmartScreen through it. SmartScreen collects information about users and sends it to Microsoft, as described in the [Microsoft Privacy Statement](https://aka.ms/privacy) and in the section on SmartScreen of the [Microsoft Edge privacy whitepaper](https://learn.microsoft.com/en-us/legal/microsoft-edge/privacy#smartscreen). WebView2 also sends required diagnostic data to Microsoft, and a report when it crashes. Whether it sends optional diagnostic data depends on the setting of Windows under **Privacy & security > Diagnostics & feedback**. Microsoft describes this [here](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/data-privacy). We do not receive any of it.

If you open OTCenter in a browser instead of its window, the rules of that browser apply.

## What leaves the computer because you want it

- **Your devices.** OTCenter connects to the addresses that you enter: PLCs, panels, computers, brokers and others. It sends them the questions of their protocol and the user name and password that you gave for them. Many protocols of industrial devices are not encrypted. If you enter an address on the internet, the connection goes there.
- **Loading a program onto an ESP board.** It happens when an engineer starts it. OTCenter sends the board a signed order through your own MQTT broker: the name and the MAC address of the board, the name, version and checksum of the program, and the address of OTCenter. The board fetches the program from OTCenter over an encrypted connection. If you enter no time server for the settings file of the board, the board asks `pool.ntp.org` on the internet for the time.
- **The second copy.** When you set it up, the copy goes to the disk or network folder that you choose. It holds the whole database with the users, the programs and their history, the files taken from panels, the names of the computer and the plant and, if you want, card images and recordings of screens. Passwords of devices are encrypted in it, the rest is not.
- **Other computers.** At first OTCenter answers only on the computer it runs on. When an administrator switches on **Network access**, other computers can sign in over an encrypted connection.
- **The bridge.** From an engineering computer where you set it up, it sends to your OTCenter server, over an encrypted connection: the project files of the folders that you allowed, the name of the computer, **the Windows user name of the person signed in at that computer** and the version of the bridge. The user name is there to show who may have changed the files.
- **Links.** Links to our site, to GitHub, to documents of makers or to the web pages of your panels open in your browser, and only when you click them.

## What OTCenter keeps, and for how long

It is in `C:\ProgramData\OTCenter`. Only the service of OTCenter and the administrators of the computer can open this folder. If you chose another folder for the backups, you decide who can open it. The package without installation keeps its data in the folder `data` beside the program, and the same is true there.

| What | How long |
|---|---|
| Users: user name, full name, role, a hash of the password (Argon2), day of creation | Until an administrator deletes the user |
| Sessions: only a hash of the key | 12 hours |
| Devices, areas, plans and notes; user names and passwords for devices and network folders, the passwords encrypted | Until you delete them |
| Audit trail: who signed in, who did what, and when | Not deleted by itself. It stays after a user is deleted, because it would prove nothing otherwise |
| Events, with the name of the person who confirmed them | Until the device is deleted. Events of OTCenter itself are not deleted |
| Programs of devices and their history, with the name of the person who added or approved a version. For versions from the bridge this is the Windows user name and the name of the computer | The list is deleted with the device. The files in the backup folder, and the names in the history there, stay until somebody deletes them by hand |
| Bridges: the name you gave, the name of the computer, the version of the bridge, the time of the last contact | Until you remove the bridge |
| Jobs (backups, copies, work with cards, loading), with the name of the person who started them | The last 2000; older ones are deleted when the server starts |
| Who opened the screen of a panel, when and for what reason, also for people who only watched | Until the device is deleted |
| Recordings of screens that somebody controlled: the picture, not the keys | 30 days, can be changed or switched off. There is no recording of the picture when somebody only watches |
| Recipe and log files from panels | Logs 365 days, can be changed; recipes until the device is deleted |
| Images of memory cards, with the name of the person who made the image and who verified a card | The files until somebody deletes them by hand, the names until the device is deleted |
| Response times of devices | 30 days |
| Logs of the server | 14 days |

The browser or the window keeps a cookie for the session (12 hours), the settings of the appearance and the last devices you opened. The window keeps these, its size and its place in `%LOCALAPPDATA%\OTCenter`. On the computer where the bridge runs, the bridge writes the address of your server, its own key and the list of the folders you allowed to the folder of the same name.

OTCenter does not store the IP addresses of the people who sign in. It does not read the location of the computer, its camera, its microphone or its contacts.

## What you can do

- **See:** every user sees his own account under Settings. An administrator sees all users and the audit trail.
- **Correct and delete:** under **Settings > Users** an administrator changes the role and the password of a user, closes the account or deletes it. A name that was entered cannot be changed; delete the user and add a new one. The audit trail, the events, the history of the programs and the other records in the table above that hold the name of a person keep the user name.
- **Delete everything:** remove OTCenter from the list of apps of Windows and choose to delete the data. A silent removal keeps the data; an administrator can then delete the folder `C:\ProgramData\OTCenter`. Backups in other folders, second copies and the files of the window and the bridge of other Windows users have to be deleted by hand.

Who runs OTCenter in a plant decides which people are entered as users and who may see the data. If the data is about employees, the law of your country may ask you to inform them. We cannot see this data, so requests about it have to go to whoever runs that OTCenter.

## Project page and demo

The pages under `ubden.github.io/otcenter` are separate from the program. They hold no counters, cookies or advertisements; your choice of language and theme stays in your browser. The demo runs entirely in your browser and sends nothing that you type. GitHub hosts the pages and, like every web server, sees the IP addresses of visitors: [GitHub privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).

## When you write to us

If you write to support@ubden.com, we receive what you write and your address, and use it to answer you. Reports on GitHub are public. Please send no passwords and no programs of your plant.

## Changes

When the program sends or keeps something else, this page changes with it. All earlier versions are in the [history of this file](https://github.com/ubden/otcenter/commits/main/docs/privacy.md).
