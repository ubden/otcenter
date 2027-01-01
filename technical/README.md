# Technical details

One JSON file per manufacturer, `technical/<vendor>.json` (a maker with a separate file for panels may have
one here too). It says for each model **where** every socket and terminal is, **what it is for** and **what each contact
carries**, what the device takes and gives in volts, amperes and watts, how it works, and what its fault lamps and codes mean. The library page shows it when somebody looks closely at a device. The format is written down in
`web/src/technical/types.ts`; `node technical/check.mjs [vendor]` checks it.

## Rules

1. **Never invent a value.** A wrong voltage destroys a device and can hurt somebody. What no document says is left out;
   the page then says that no source was found. That is a good result.
2. **Every set names its documents** (`sources`), with the page, table or figure (`where`). Read the page, not the
   extract of a search engine. Prefer the maker's manual, then a data sheet at a distributor.
3. Turkish and English both, in your own short and plain words. No sentence is copied from a manual. Turkish is written
   with its own letters and is what a Turkish electrician would say: `besleme`, `ortak uç`, `ekran (blendaj)`, `giriş`, `çıkış`.
4. Levels are exact and as the maker gives them: `24 V DC (20,4–28,8 V)` in Turkish, `24 V DC (20.4–28.8 V)` in English.
5. Nothing here explains how to get around a password, a lock or a safety function.

## A file

```json
{
  "vendor": "siemens",
  "sources": { "cpu31x": { "title": "CPU 31xC and CPU 31x: Technical specifications", "url": "https://…" } },
  "sets": [
    {
      "models": ["siemens.s7-300.*"],
      "sources": [{ "of": "cpu31x", "where": "p. 2-10" }],
      "terms": { "L+": { "role": "supply_in", "level": { "tr": "24 V DC", "en": "24 V DC" }, "what": { "tr": "…", "en": "…" } } },
      "connections": [
        {
          "id": "x1", "label": "X1 MPI/DP", "is": "mpi", "socket": "db9_female", "face": "front",
          "at": { "part": "serial", "index": 0 }, "placed": true,
          "purpose": { "tr": "…", "en": "…" }, "level": { "tr": "RS-485, 187,5 kbit/s …", "en": "…" },
          "tips": [{ "tr": "…", "en": "…" }]
        }
      ]
    }
  ]
}
```

A model takes the connections of **all** sets that name it, so what a family has in common stands once and a set for one
model adds what only that one has. An `id` may be there only once per model.

## A set

- `about`: what the device does in a plant and how it works, three to five sentences for somebody who meets it for the first time.
- `values`: what it takes and gives, as the maker states it: `supply` (voltage with its limits), `current` (typical and highest), `inrush`, `power` (W, power loss), `fuse`,
  `sensor_supply` (what it can feed to sensors), `input` (type, voltage of 0 and 1, current), `output` (transistor, relay or triac, amperes per point and per common), `analog_input`, `analog_output`,
  `bus_supply`, `battery`, `isolation`, `temperature`, `protection` (IP). Leave out what no document says.
- `faults`: `{ "sign": "SF", "lamp": "SF", "meaning": …, "remedy": … }`. First every fault lamp of the front with what it does, then the codes a technician meets most
  (5 to 15 per family), as the device or its software shows them. `sign` is plain text where it is only a name or a code (`"E01"`), and `{ "tr": "BF yanıp sönüyor", "en": "BF flashes" }` where it has words. What a display shows stays as it is printed there. `lamp` is the name in our drawing. `remedy` is what to look at, in the order one does it. Never how to get around a safety function.

## A connection

- `label`: exactly as printed on the device. Empty when nothing is printed.
- `is`: what it is electrically: a port kind of the library (`ethernet`, `rs485`, `mpi`, `usb_a`, `sd`, …) or `power`, `io`
  (digital terminals), `analog`, `relay`, `ground`, `video`, `antenna`, `battery`, `switch`, `other`. For every port kind the number of
  connections must be the number in `ports` of the model; `optional` ones do not count. Where one model of the library is sold in several
  types (24 V DC or mains, transistor or relay), `type` names the type that has this connection, as the label of the device says it: `"DC/DC/DC"`,
  `"AC/DC/Relay"`. What all types have stays without it. The page lets one choose the type. When the library is wrong, say so
  in the report and do not bend the data.
- `socket`: what it looks like, see `SOCKETS` in `types.ts`. `switch` is a slide or toggle switch, `button` a push button, `dial` one that is turned.
- `face`: `front`, `top`, `bottom`, `left`, `right`, `back` of the device as it is mounted: a PLC on its rail, a panel in its door. Sockets on the
  underside of the box of a panel are `bottom`; those that point away from the operator are `back`.
- `at`: **front**: `{ "part": "ethernet", "index": 0 }` is the first socket of this kind in our drawing, counted as
  `node technical/check.mjs --parts <model id>` lists them. A switch, dial, button, battery or plug that the front draws is named the same way
  (`switch`, `button`, `battery`, `connector`); otherwise the page would draw a second one over it. Where our front shows nothing, for example because a cover
  is closed over it, give `{ "x": 12, "y": 90 }` (centre in millimetres from the upper left corner of this face, as one looks at it) or
  `{ "edge": "top" }`, and `"covered": true` if a door or cover has to be opened. **Other faces**: `x`/`y`, or an edge, or nothing; then the
  drawing puts all of them in a row, in the order of the file. Looking at the `bottom` the front of the device is up; at the `top` it
  is down; at the `left` side the front is on the right hand; the `back` is seen from behind.
- `placed`: `true` only when a document shows or measures the place. Without it the page says that the place is approximate.
- `turned`: how it stands, when a document shows it. Left out, an Ethernet socket has its latch below and a D-sub its long row above. `true` is a quarter turn
  clockwise (latch left, long row right, first terminal above), `"left"` a quarter turn the other way (latch right, long row left), `"over"` upside down.
- `row`: the id of a row of `pins` in the library that this connection is, with the same contact names, or a list of ids for a socket of several rows. Several entries may name the
  same row when they have all its contacts between them. A row that nothing names stands in the page on its own, on the front. A contact that is not explained under its
  printed name takes the meaning of its address, `GPIO26` for `G26`.
- `pitch`: distance of two terminals in millimetres, when a document gives it.
- `rows`: contacts as printed, row by row, from left to right as one looks at the face: `[["L1", "N", "PE"], ["1M", ".0", ".1"]]`. All of them, also the unused. A row of
  a drawn strip must have as many as the drawing. The rows of a D-sub go by number, `[["1", "2", "3", "4", "5"], ["6", "7", "8", "9"]]`, because the drawing counts them so, as socket
  and as plug. Two rows of screws of which one has a contact more are drawn staggered by half a contact. For a D-sub or RJ45 with the usual assignment leave `rows` out: `standard.json`
  has it. When the maker uses it differently, give `rows` with the numbers and explain them in `terms`.
- `terms`: meaning by printed name. `"X*"` stands for every name that begins with X; the longest match counts. `signal` is the name in the documents when
  only a number is printed. `role` is one of `supply_in`, `supply_out`, `zero` (0 V, M, COM of a supply), `earth`, `common`, `input`,
  `output`, `analog_in`, `analog_out`, `data`, `control`, `shield`, `unused`. `level` is voltage and current; `what` one or two sentences; `tip` what goes wrong in practice.
- `purpose`: one or two sentences: what it is for, what is connected here.
- `cable`: for every serial, bus and programming socket: the cable by its type or order code, and for one's own cable which contact goes where on the other end. For Ethernet only what is special.
- `switched`: Ethernet only, for a device with more than one port: `true` if they work as a switch, so that a line of devices can be built; `false` if they are separate interfaces. Speed goes into `level`.
- `tips`: how an engineer does it: termination, longest line, order of work, typical mistake. One to four, each short. General advice
  for every socket of a kind belongs into `standard.json` and is not repeated. There `for` is an expression that the label or the English purpose of the
  connection must match, and `boards` keeps a tip to boards with pins (`true`) or away from them (`false`).
