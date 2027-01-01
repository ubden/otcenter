import type { Model } from '../api/types/Model.ts'
import type { Pin } from '../api/types/Pin.ts'
import type { Text } from '../api/types/Text.ts'
import type {
  At,
  ConnectionEntry,
  ConnectionKind,
  Face,
  Fault,
  Role,
  Socket,
  Source,
  SourceRef,
  StandardFile,
  TechnicalFile,
  TechnicalSet,
  Term,
  ValueKind,
} from './types.ts'

export type Evidence = 'maker' | 'standard'

/** One contact with what it carries. `known` is left out where no source explains it. */
export interface Contact {
  /** As printed, or its number. */
  name: string
  known?: Term & { by: Evidence }
  /** Of a board: what the library has about it. */
  pin?: Pin
}

export interface Reference extends Source {
  where: string
}

export interface Connection
  extends Omit<ConnectionEntry, 'face' | 'purpose' | 'rows' | 'terms' | 'sources' | 'tips' | 'level'> {
  /** Unknown where only the list of ports speaks of it. */
  face?: Face
  purpose?: Text
  level?: Text
  rows: Contact[][]
  /** What the maker of this device recommends, and what holds for every socket of this kind. */
  tips: Text[]
  usualTips: Text[]
  sources: Reference[]
  standard: Reference[]
}

export interface Technical {
  connections: Connection[]
  /** For the whole device. */
  tips: Text[]
  about?: Text
  values: Partial<Record<ValueKind, Text>>
  faults: (Omit<Fault, 'sources'> & { sources: Reference[] })[]
  sources: Reference[]
  /** Whether its connections were read in a document, or only the ports of the library are known. */
  documented: boolean
}

/** Whether `pattern` names `id`; a `*` at its end stands for any ending. */
export const matches = (pattern: string, id: string) =>
  pattern.endsWith('*') ? id.startsWith(pattern.slice(0, -1)) : pattern === id

type Terms = Record<string, Term>

/** The meaning of a printed name: the name itself goes before patterns, a longer pattern before a shorter one. */
export function term(name: string, ...dictionaries: (Terms | undefined)[]): Term | undefined {
  for (const terms of dictionaries) {
    if (!terms) continue
    if (Object.hasOwn(terms, name)) return terms[name]
    const found = Object.keys(terms)
      .filter((k) => k.endsWith('*') && matches(k, name))
      .sort((a, b) => b.length - a.length)[0]
    if (found) return terms[found]
  }
}

const names = (set: TechnicalSet, id: string) => set.models.some((m) => matches(m, id))
export const setsOf = (id: string, file: TechnicalFile): TechnicalSet[] => file.sets.filter((s) => names(s, id))

/** Every source once, with all its places. */
const references = (refs: SourceRef[], sources: Record<string, Source>): Reference[] =>
  merged(refs.flatMap(({ of, where }) => (sources[of] ? [{ ...sources[of], where }] : [])))

/** Every document once, with all its pages. */
export function merged(list: Reference[]): Reference[] {
  const out = new Map<string, Reference & { pages: Set<string> }>()
  for (const { where, ...source } of list) {
    const key = `${source.url} ${source.title}`
    const known = out.get(key) ?? { ...source, where, pages: new Set() }
    for (const page of where.split('; ')) if (page) known.pages.add(page)
    out.set(key, known)
  }
  return [...out.values()].map(({ pages, ...source }) => ({ ...source, where: [...pages].join('; ') }))
}

/** How a port of the library usually looks and which part of a drawing it is. */
const USUAL: Partial<Record<ConnectionKind, [Socket, string?]>> = {
  ethernet: ['rj45', 'ethernet'],
  fiber: ['fiber'],
  rs232: ['db9_male', 'serial'],
  rs485: ['db9_female', 'serial'],
  rs422: ['db9_female', 'serial'],
  mpi: ['db9_female', 'serial'],
  profibus: ['db9_female', 'serial'],
  can: ['db9_male', 'serial'],
  usb_a: ['usb_a', 'usb_a'],
  usb_b: ['usb_b', 'usb_b'],
  usb_mini: ['usb_mini', 'usb_mini'],
  usb_micro: ['usb_micro', 'usb_micro'],
  usb_c: ['usb_c', 'usb_c'],
  sd: ['sd', 'card'],
  micro_sd: ['micro_sd', 'card'],
  cf: ['cf', 'card'],
  hdmi: ['hdmi', 'hdmi'],
  audio: ['audio'],
  expansion: ['board'],
}
/** Sockets whose contacts are the same on every device, so the standard may explain them without its document. */
const SAME = ['ethernet', 'profibus', 'mpi', 'usb_a', 'usb_b', 'usb_mini', 'usb_micro', 'usb_c', 'hdmi']
/**
 * Sockets that look alike but carry something else: the small HDMI ones number their contacts in
 * another way, USB 3 has five more, and a socket for RS-232 and RS-485 has no standard at all.
 */
const OTHERWISE = /(micro|mini).?hdmi|usb.?3|superspeed|232.*4(22|85)|4(22|85).*232/i

const ROLE_OF_PIN: Record<Pin['kind'], Role> = {
  signal: 'signal',
  power: 'supply',
  ground: 'zero',
  control: 'control',
  unused: 'unused',
}

/**
 * All that is known about a model. Where no document was read yet the ports of the library stand in
 * with what holds for every such socket. `drawn` tells how many parts of a kind our front has.
 */
export function technicalOf(
  model: Pick<Model, 'id' | 'ports' | 'pins'>,
  files: TechnicalFile[],
  standard: StandardFile,
  drawn: Record<string, number> = {},
): Technical {
  const sets = files.flatMap((file) => setsOf(model.id, file).map((set) => ({ set, file })))
  const dictionaries = sets.map(({ set }) => set.terms)
  const isBoard = model.pins.length > 0
  const usual = ({
    is,
    label,
    purpose,
    socket,
  }: Pick<ConnectionEntry, 'is' | 'label'> & Partial<Pick<ConnectionEntry, 'purpose' | 'socket'>>) => {
    const kind = standard.kinds[is]
    const about = `${label} ${purpose?.en ?? ''}`
    // The advice about a supply is about wires and terminals, not about an adapter that one plugs in.
    const usualTips = (socket === 'dc_jack' ? [] : (kind?.tips ?? []))
      .filter((t) => (!t.for || new RegExp(t.for).test(about)) && (t.boards ?? isBoard) === isBoard)
      .map(({ tr, en }) => ({ tr, en }))
    return { level: kind?.level, purpose: kind?.purpose, usualTips, refs: kind?.sources ?? [] }
  }
  const contactsOf = (
    { is, socket, label, rows, turned }: Pick<ConnectionEntry, 'is' | 'socket' | 'label' | 'rows' | 'turned'>,
    own: (Terms | undefined)[],
  ) => {
    const general = OTHERWISE.test(label) ? undefined : standard.pinouts[`${is}/${socket}`]
    const explain = (name: string): Contact => {
      const maker = term(name, ...own)
      if (maker) return { name, known: { ...maker, by: 'maker' } }
      const known = general && term(name, general.terms)
      return known ? { name, known: { ...known, by: 'standard' } } : { name }
    }
    const printed = rows ?? general?.rows ?? []
    // A strip that stands upright is one row, also where it was written down contact by contact.
    const upright = turned && turned !== 'over' && printed.length > 1 && printed.every((row) => row.length === 1)
    const all = (upright ? [printed.flat()] : printed).map((row) => row.map(explain))
    const asked = all.flat().some((c) => c.known?.by === 'standard')
    return { rows: all, refs: asked ? (general?.sources ?? []) : [] }
  }

  const written = sets.flatMap(({ set, file }) =>
    (set.connections ?? []).map((c): Connection => {
      const { rows, terms, tips = [], sources, purpose, level, ...rest } = c
      const others = dictionaries.filter((d) => d !== set.terms)
      const contacts = contactsOf(c, [terms, set.terms, ...others])
      // What the library knows about each contact goes along to the side where the row is.
      findPins(
        contacts.rows,
        rowsOf(c).flatMap((id) => model.pins.find((r) => r.id === id)?.pins ?? []),
      )
      for (const x of contacts.rows.flat()) {
        const known = !x.known && x.pin?.address && term(x.pin.address, terms, ...dictionaries)
        if (known) x.known = { ...known, by: 'maker' }
      }
      const kind = usual(c)
      return {
        ...rest,
        purpose,
        level: level ?? kind.level,
        rows: contacts.rows,
        tips,
        usualTips: kind.usualTips,
        sources: references([...(sources ?? []), ...set.sources], file.sources),
        // Named only where something of it is read: a tip, or the usual voltage.
        standard: references(
          [...(kind.usualTips.length || (!level && kind.level) ? kind.refs : []), ...contacts.refs],
          standard.sources,
        ),
      }
    }),
  )
  const connections = written.length ? written : fromPorts()
  // Everything that a module has may be one row of contacts, and those stand in the library.
  const documented = written.length > 0 || (sets.length > 0 && !connections.length)
  // Boards name every contact in the library itself, most of them on the front.
  const elsewhere = new Set(written.flatMap(rowsOf))
  for (const row of model.pins) {
    if (elsewhere.has(row.id)) continue
    connections.push({
      id: ROW + row.id,
      label: row.id,
      is: 'io',
      socket: 'header',
      face: 'front',
      rows: [
        row.pins.map((pin) => {
          const known =
            term(pin.name, ...dictionaries) ?? (pin.address ? term(pin.address, ...dictionaries) : undefined)
          return { name: pin.name, pin, known: known && { ...known, by: 'maker' } }
        }),
      ],
      tips: [],
      usualTips: [],
      sources: references(
        sets.flatMap(({ set }) => (set.terms ? set.sources : [])),
        Object.assign({}, ...files.map((f) => f.sources)),
      ),
      standard: [],
    })
  }

  return {
    connections,
    documented,
    tips: sets.flatMap(({ set }) => set.tips ?? []),
    about: sets.findLast(({ set }) => set.about)?.set.about,
    // What a set says about one model goes before what the family has in common.
    values: Object.assign({}, ...sets.map(({ set }) => set.values)),
    faults: sets.flatMap(({ set, file }) =>
      (set.faults ?? []).map((f) => ({
        ...f,
        sources: references(f.sources?.length ? f.sources : set.sources, file.sources),
      })),
    ),
    sources: merged(sets.flatMap(({ set, file }) => references(set.sources, file.sources))),
  }

  function fromPorts(): Connection[] {
    const used: Record<string, number> = {}
    return model.ports.flatMap((port, i) => {
      const is = port.kind as ConnectionKind
      // The same contacts as the rows of pins.
      if (isBoard && is === 'expansion') return []
      const [socket, part] = USUAL[is] ?? ['board']
      return Array.from({ length: port.count }, (_, k): Connection => {
        const index = part ? (used[part] ?? 0) : 0
        if (part) used[part] = index + 1
        const shown = !!part && index < (drawn[part] ?? 0)
        const kind = usual({ is, label: port.label })
        const contacts = SAME.includes(is) ? contactsOf({ is, socket, label: port.label }, []) : { rows: [], refs: [] }
        return {
          id: `port-${i}-${k}`,
          label: port.label && port.count > 1 ? `${port.label} (${k + 1})` : port.label,
          is,
          socket,
          ...(shown ? { face: 'front' as const, at: { part, index } } : {}),
          purpose: kind.purpose,
          level: kind.level,
          rows: contacts.rows,
          tips: [],
          usualTips: kind.usualTips,
          sources: [],
          standard: references([...kind.refs, ...contacts.refs], standard.sources),
        }
      })
    })
  }
}

export const roleOf = (c: Contact): Role | undefined => c.known?.role ?? (c.pin && ROLE_OF_PIN[c.pin.kind])

/**
 * Gives each contact its pin of the library. A name that stands several times, such as GND,
 * takes the pin that lies next to those of its neighbours.
 */
function findPins(rows: Contact[][], pins: Pin[]) {
  const free = new Set(pins.keys())
  const named = (name: string) => [...free].filter((i) => pins[i]!.name === name)
  const found = new Map<Contact, number>()
  const take = (x: Contact, i: number) => {
    free.delete(i)
    found.set(x, i)
    x.pin = pins[i]
  }
  for (const x of rows.flat()) {
    const [i, ...more] = named(x.name)
    if (i !== undefined && !more.length) take(x, i)
  }
  for (const row of rows) {
    const open = new Set([...row.keys()].filter((i) => !found.has(row[i]!)))
    while (open.size) {
      // From the contacts that have their pin outwards.
      const steps = [...open].map((i) => {
        const near = [-1, 1].flatMap((way) => {
          for (let d = 1; row[i + way * d]; d++) {
            const pin = found.get(row[i + way * d]!)
            if (pin !== undefined) return [{ d, pin }]
          }
          return []
        })
        return { i, near, away: Math.min(...near.map((n) => n.d)) }
      })
      const { i, near } = steps.sort((a, b) => a.away - b.away)[0]!
      open.delete(i)
      const off = (pin: number) => near.reduce((sum, n) => sum + Math.abs(pin - n.pin), 0)
      const [best] = named(row[i]!.name).sort((a, b) => off(a) - off(b) || a - b)
      if (best !== undefined) take(row[i]!, best)
    }
  }
}

/** The rows of the library that a connection stands for. */
export const rowsOf = ({ row = [] }: Pick<ConnectionEntry, 'row'>): string[] => (Array.isArray(row) ? row : [row])

/** Rows of pins stand in the library itself, and every drawing of a board has them. */
export const isRow = (c: { id: string }) => c.id.startsWith(ROW)
const ROW = 'row-'

export const isPart = (at: At | undefined): at is { part: string; index: number } => !!at && 'part' in at
