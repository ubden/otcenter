import type { Entry } from '../../../api/queries'
import type { DeviceInput, FoundDevice, FoundWay } from '../../../api/types'
import { fold } from '../../../text'
import { type Filter, recognise } from '../../library/search'

/** What the search told about one address. */
export type Found = FoundDevice & { known: string[] }

/**
 * How well a device fits what is looked for. `answers` speaks the right protocol and says nothing about its model,
 * `maker` is only the network card.
 */
export const FITS = ['model', 'family', 'vendor', 'maker', 'answers', 'other'] as const
export type Fit = (typeof FITS)[number]

export interface Wanted {
  /** The chosen model, or nothing while any device is looked for. */
  entry?: Entry
  driver?: string | null
  /** The protocol goes over a broker, so the address of the device itself is of no use. */
  isBehindBroker?: boolean
}

export interface Hit {
  found: Found
  /** The model that the device names itself. */
  entry?: Entry
  way?: FoundWay
  fit: Fit
}

const isBare = (w: FoundWay) => !w.identity.model && !w.identity.order_code && !w.identity.name && !w.identity.vendor

/** The way in: the one that was asked for, else the one that tells most. */
function wayOf(d: Found, { driver }: Wanted, entry: Entry | undefined): FoundWay | undefined {
  const own = [driver, entry?.family.driver, ...(entry?.family.other_drivers.map((o) => o.driver) ?? [])]
  for (const id of own) {
    const way = id && d.ways.find((w) => w.driver === id)
    if (way) return way
  }
  return d.ways.find((w) => !isBare(w) && w.driver !== 'ping') ?? d.ways[0]
}

/** Whether the protocol tells more than that somebody is there. */
const isTold = (driver: string | null | undefined) => !!driver && driver !== 'ping' && driver !== 'tcp'
const speaks = (d: Found, driver: string | null | undefined) =>
  isTold(driver) && d.ways.some((w) => w.driver === driver)

const makes = (e: Entry, name: string | null | undefined) =>
  !!name && [e.vendor.name, ...e.vendor.former_names].some((v) => fold(name).includes(fold(v)))

function fitOf(d: Found, { entry: wanted, driver, isBehindBroker }: Wanted, entry: Entry | undefined): Fit {
  if (isBehindBroker) return speaks(d, driver) ? 'answers' : 'other'
  if (wanted && entry?.model.id === wanted.model.id) return 'model'
  if (wanted && entry?.family.id === wanted.family.id) return 'family'
  // It says what it is, and that is something else.
  if (wanted && entry && entry.vendor.id !== wanted.vendor.id) return 'other'
  if (wanted && d.ways.some((w) => makes(wanted, w.identity.vendor))) return 'vendor'
  if (wanted && d.vendor === wanted.vendor.id) return 'maker'
  // A ping says nothing about what answers it.
  return speaks(d, driver) ? 'answers' : 'other'
}

const number = (ip: string) => ip.split('.').reduce((n, part) => n * 256 + Number(part), 0)

/** The best ones first; in a search for anything, those that say what they are. */
export function hits(found: Iterable<Found>, wanted: Wanted, entries: Entry[]): Hit[] {
  const all = [...found]
    // This computer is only of interest when the device runs on it, such as Node-RED or a broker.
    .filter((d) => !d.is_this_computer || speaks(d, wanted.driver))
    .map((d): Hit => {
      const named = d.ways.map((w) => recognise(entries, w.identity)).find(Boolean)
      return { found: d, entry: named, way: wayOf(d, wanted, wanted.entry ?? named), fit: fitOf(d, wanted, named) }
    })
  const says = (h: Hit) => (h.entry ? 0 : h.way && !isBare(h.way) ? 1 : h.found.vendor ? 2 : 3)
  // What is in the plant already is only good to know.
  const isKnown = (h: Hit) => Number(h.found.known.length > 0)
  return all.sort(
    (a, b) =>
      (wanted.entry ? FITS.indexOf(a.fit) - FITS.indexOf(b.fit) : 0) ||
      isKnown(a) - isKnown(b) ||
      (wanted.entry ? 0 : says(a) - says(b)) ||
      number(a.found.address) - number(b.found.address),
  )
}

/**
 * Those worth showing at once. The others are behind a button. Where nothing fits they are shown, unless a protocol
 * was asked for that none of them speaks and `all` is not wanted.
 */
export function sorted(list: Hit[], wanted: Wanted, all?: boolean): { first: Hit[]; others: Hit[] } {
  if (!wanted.entry) return { first: list, others: [] }
  const first = list.filter((h) => h.fit !== 'other')
  const others = list.filter((h) => h.fit === 'other')
  return first.length || (isTold(wanted.driver) && !all) ? { first, others } : { first: others, others: [] }
}

/** The same device for a model that somebody chose by hand: only a way in that this model has. */
export function hitFor(hit: Hit, { family }: Entry): Hit {
  const own = [family.driver, ...family.other_drivers.map((o) => o.driver)]
  const ways = own.flatMap((id) => hit.found.ways.find((w) => w.driver === id) ?? [])
  return { ...hit, way: ways.includes(hit.way!) ? hit.way : ways[0] }
}

/** The connection that was found, over what stands in the form. */
export function settingsOfHit(
  { found, way }: Hit,
  now: Pick<DeviceInput, 'driver' | 'options' | 'port'>,
): Pick<DeviceInput, 'host' | 'driver' | 'options' | 'port'> {
  const { driver, options, port } = now
  // Only a network card answered, so what was planned stays.
  if (!way || (way.driver === 'ping' && driver)) return { host: found.address, driver, options, port }
  const isSame = way.driver === driver
  return {
    host: found.address,
    driver: way.driver,
    options: { ...(isSame && options), ...way.options },
    port: way.port ?? (isSame ? port : null),
  }
}

/** Where in the library to look for a device that does not name its model. A screen in the network is a panel's. */
export const hintsOf = ({ found }: Hit): Partial<Filter> => ({
  vendor: found.vendor ?? '',
  kind: found.vendor && found.ports.includes(5900) ? 'hmi' : '',
})

/** The name that an engineer gave the device, which saves typing one. */
export const nameOf = ({ found }: Hit) => found.ways.map((w) => w.identity.name).find(Boolean) ?? ''
