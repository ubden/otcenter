import type { Device, DiscoveryInput, DiscoveryStep, FoundDevice, FoundWay } from '../api/types'
import type { Identity } from '../api/types/Identity'
import type { Lang } from '../prefs'
import { said } from './names'
import type { Plant } from './plant'
import { rest } from './recorded'
import { invalid, Refusal } from './refusal'
import type { World } from './world'

/** Where the virtual plant lies, inside this computer as with the real server. */
export const NETWORK = '127.77.0.0/26'
const MOST = 1024
/** Steps of one search and the time between them: long enough to see that devices appear one after another. */
const STEPS = 32
const PACE = 90

const identity = (known: Partial<Identity>): Identity => ({
  vendor: null,
  model: null,
  order_code: null,
  serial: null,
  firmware: null,
  hardware: null,
  name: null,
  extra: {},
  ...known,
})
const way = (driver: string, known: Partial<Identity>, more: Partial<FoundWay> = {}): FoundWay => ({
  driver,
  port: null,
  options: {},
  identity: identity(known),
  asks_password: false,
  ...more,
})

/** Devices that stand in the network and that nobody has added yet, so that there is something to find. */
const STRANGERS: (Pick<FoundDevice, 'address' | 'ways' | 'vendor'> & Partial<FoundDevice>)[] = [
  {
    address: '127.77.0.51',
    vendor: 'siemens',
    ports: [102],
    ways: [
      way('s7', {
        vendor: 'Siemens',
        model: 'CPU 315-2 PN/DP',
        order_code: '6ES7 315-2EH14-0AB0',
        firmware: 'V3.2.17',
        name: 'Şişirme PLC',
      }),
    ],
  },
  {
    address: '127.77.0.52',
    vendor: 'siemens',
    ports: [102, 443],
    ways: [
      way(
        'siemens-web',
        {
          vendor: 'Siemens',
          model: 'CPU 1511-1 PN',
          order_code: '6ES7 511-1AK02-0AB0',
          firmware: 'V2.9.4',
          name: 'Depo PLC',
        },
        { asks_password: true },
      ),
    ],
  },
  {
    address: '127.77.0.53',
    vendor: 'rockwell',
    ports: [44818],
    ways: [
      way('cip', {
        vendor: 'Rockwell Automation',
        model: '1769-L24ER-QB1B/A LOGIX5324ER',
        order_code: '1769-L24ER-QB1B',
        firmware: '33.11',
      }),
    ],
  },
  { address: '127.77.0.54', vendor: 'delta', maker: 'Delta Electronics', ports: [21, 5900], ways: [way('ping', {})] },
  {
    address: '127.77.0.55',
    vendor: 'schneider',
    ports: [502],
    ways: [
      way('modbus', {
        vendor: 'Schneider Electric',
        model: 'TM221CE24T',
        order_code: 'TM221CE24T',
        firmware: '01.13.01.00',
      }),
    ],
  },
]

const number = (ip: string) => ip.split('.').reduce((n, part) => n * 256 + Number(part), 0)

/** First and last address of `192.168.0.0/24`, `192.168.0.10-50`, two whole addresses or a single one. */
export function rangeOf(text: string): [number, number] {
  const address = String.raw`(?:\d{1,3}\.){3}\d{1,3}`
  const [, from, bits, to] =
    new RegExp(`^(${address})(?:/(\\d{1,2})|\\s*-\\s*(${address}|\\d{1,3}))?$`).exec(text.trim()) ?? []
  if (!from || (to ?? from).split('.').some((p) => Number(p) > 255) || Number(bits) > 32) throw invalid('range')
  const first = number(from)
  if (bits) {
    const size = 2 ** (32 - Number(bits))
    const start = Math.floor(first / size) * size
    // The network itself and the call to everybody are no devices.
    return size > 2 ? [start + 1, start + size - 2] : [start, start + size - 1]
  }
  const last = to ? number(to.includes('.') ? to : from.replace(/\d+$/, to)) : first
  if (last < first) throw invalid('range')
  return [first, last]
}

/** What stands in the network of the virtual plant now. */
async function standing(world: World, plant: Plant): Promise<Map<string, FoundDevice>> {
  const { drivers } = await rest()
  const all = new Map<string, FoundDevice>()
  const add = (d: Pick<FoundDevice, 'address'> & Partial<FoundDevice>) =>
    all.set(d.address, { mac: null, maker: null, vendor: null, ways: [], ports: [], is_this_computer: false, ...d })
  for (const d of STRANGERS) add(d)
  for (const d of world.base.devices) {
    const its = world.devices.find((x) => x.id === d.id) ?? d
    if (!d.driver || (plant.isOurs(its.id) && plant.isAway(its.id))) continue
    const info = drivers.find((x) => x.id === d.driver)
    const port = d.port ?? info?.default_port
    // Many devices share a broker, and only its address can be found.
    if (info?.transport === 'mqtt') {
      add({ address: d.host, ports: port ? [port] : [] })
      continue
    }
    const known = world.base.status.find((s) => s.device_id === d.id)?.identity
    add({
      address: d.host,
      vendor: d.model_id.split('.')[0] ?? null,
      ports: port ? [port] : [],
      ways: [
        {
          ...way(d.driver, known ?? {}),
          port: d.port,
          options: d.options as FoundWay['options'],
          asks_password: d.has_password,
        },
      ],
    })
  }
  return all
}

/** Goes through a range like the server does, one line for each thing that it finds out. */
export async function search(
  world: World,
  plant: Plant,
  { range, driver }: DiscoveryInput,
  lang: () => Lang,
): Promise<ReadableStream<string>> {
  const [first, last] = rangeOf(range)
  const total = last - first + 1
  if (total > MOST) throw new Refusal(422, 'range_too_large')
  world.note('network.search', range.trim(), { driver: driver ?? null })
  const there = await standing(world, plant)
  const isReachedOnly = driver === 'ping' || driver === 'tcp'
  const { drivers } = await rest()
  const wanted = drivers.find((i) => i.id === driver)
  // A broker carries the protocol that is looked for, whichever that is.
  const carries = (d: FoundDevice) => wanted?.transport === 'mqtt' && d.ports.includes(wanted.default_port)
  const found = [...there.values()]
    .map((d) =>
      carries(d)
        ? { ...d, ways: [...d.ways, { ...way(wanted!.id, {}), port: null, options: {}, asks_password: false }] }
        : d,
    )
    .filter((d) => number(d.address) >= first && number(d.address) <= last)
    .filter((d) => !driver || isReachedOnly || d.ways.some((w) => w.driver === driver) || !d.ways.length)
    .sort((a, b) => number(a.address) - number(b.address))
  // The address of a board behind a broker is that of the broker, which may serve any number of others.
  const isBehind = (x: Device) => drivers.find((i) => i.id === x.driver)?.transport === 'mqtt'
  const isHere = (d: FoundDevice) => (x: Device) => x.host === d.address && !isBehind(x)
  let done = 0
  let timer: ReturnType<typeof setTimeout> | undefined
  return new ReadableStream<string>({
    async pull(out) {
      const tell = (step: DiscoveryStep) => out.enqueue(`${JSON.stringify(said(step, lang()))}\n`)
      await new Promise((go) => {
        timer = setTimeout(go, PACE)
      })
      done = Math.min(total, done + Math.ceil(total / STEPS))
      while (found[0] && number(found[0].address) < first + done) {
        const d = found.shift()!
        tell({ kind: 'device', ...d, known: world.devices.filter(isHere(d)).map((x) => x.id) })
      }
      tell({ kind: 'progress', done, total })
      if (done < total) return
      tell({ kind: 'finished' })
      out.close()
    },
    cancel: () => clearTimeout(timer),
  })
}
