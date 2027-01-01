import type { CopyTarget, DeviceStatus, Event } from '../../api/types'
import { RESTS, type Shown } from '../../ui/attention'
import { startOfDay } from '../log/days'

export const TOPICS = ['fault', 'warning', 'link', 'mode', 'program', 'recipe', 'backup', 'identity', 'other'] as const
export type Topic = (typeof TOPICS)[number]

const TOPIC: Record<string, Topic> = {
  'device.fault': 'fault',
  'device.recovered': 'fault',
  'device.warning': 'warning',
  'device.cleared': 'warning',
  'device.offline': 'link',
  'device.online': 'link',
  'way.lost': 'link',
  'way.back': 'link',
  'way.unused': 'link',
  'device.mode': 'mode',
  'program.changed': 'program',
  'program.replaced': 'program',
  'program.maybe_replaced': 'program',
  'project.changed': 'program',
  'program.restored': 'program',
  'program.restored_open': 'program',
  'program.restored_other': 'program',
  'program.restore_failed': 'program',
  'program.restore_unknown': 'program',
  'load.done': 'program',
  'load.failed': 'program',
  'load.returned': 'program',
  'load.unknown': 'program',
  'backup.failed': 'backup',
  'data.recipe_changed': 'recipe',
  'data.logs_fetched': 'recipe',
  'data.failed': 'recipe',
  'copy.lost': 'backup',
  'copy.back': 'backup',
  'copy.restarted': 'backup',
  'copy.damaged': 'backup',
  'copy.fetched': 'backup',
  'copy.source_damaged': 'backup',
  'restore.done': 'backup',
  'device.identity': 'identity',
}

/** Something that happened, from its beginning to its end. */
export interface Incident {
  /** The event that tells it: the first one, or the last one when the first is not known. */
  event: Event
  topic: Topic
  from: number
  /** `null` while no end is recorded. Equal to `from` when it is over at once. */
  to: number | null
  /** Nobody saw the end: `to` is when OTCenter stopped looking. */
  blind?: boolean
  /** Has no duration, such as a changed program. */
  moment: boolean
  /** Nobody has said yet that they saw it. */
  open: boolean
  /** What followed it is not loaded, so its end may be there. */
  apart?: boolean
}

export const eventMark = (e: Event): Shown =>
  e.kind === 'device.offline' || e.kind === 'way.lost'
    ? 'offline'
    : e.severity === 'fault'
      ? 'fault'
      : e.severity === 'warning'
        ? 'warning'
        : 'ok'

interface Data {
  after_ms?: number
  findings?: { code: string }[]
  /** How many troubles of the same kind the device still has. */
  left?: number
  field?: string
  way?: string
  target?: string
}
const data = (e: Event) => (e.data ?? {}) as Data

export const codes = (e: Event) => (data(e).findings ?? []).map((f) => f.code)
/** The device, or what else it is about. */
export const placeOf = (e: Event) => [e.device_id, data(e).way, data(e).target].join('|')

/** Two times of the same moment, each written down in another place, are less apart than this. */
export const NEAR = 10_000

/** Joins the beginning and the end of what the server reports as two events. Both lists are newest first. */
export function incidents(events: Event[]): Incident[] {
  const old = events.toReversed()
  const running = new Map<string, Incident[]>()
  /** Of an event that names several troubles, those that are not over yet. */
  const left = new Map<Incident, Set<string>>()
  const out: Incident[] = []
  const add = (e: Event, topic: Topic, span: Pick<Incident, 'from' | 'to' | 'moment'>) => {
    const made = { event: e, topic, open: !e.acknowledged_at && e.severity !== 'info', ...span }
    out.push(made)
    return made
  }
  /** What begins anew was over before, although nobody saw its end. */
  const begin = (key: string, e: Event, topic: Topic) => {
    finish(key, e.at, true)
    const made = add(e, topic, { from: e.at, to: null, moment: false })
    running.set(key, [made])
  }
  function finish(key: string, at: number, blind?: boolean) {
    const list = running.get(key) ?? []
    for (const x of list) Object.assign(x, { to: at, blind })
    running.delete(key)
    return list.length > 0
  }
  /** Each of several troubles goes at a time of its own. */
  const clear = (key: string, e: Event, blind?: boolean) => {
    const list = running.get(key) ?? []
    const gone = codes(e)
    const mine = list.filter((x) => gone.some((c) => left.get(x)?.has(c)))
    for (const x of mine) {
      const rest = left.get(x)!
      for (const c of gone) rest.delete(c)
      if (!rest.size) Object.assign(x, { to: e.at, blind })
    }
    running.set(
      key,
      list.filter((x) => x.to === null),
    )
    return mine.length > 0
  }
  /** Troubles come one by one, and an older one lasts on. */
  const trouble = (key: string, e: Event, topic: Topic) => {
    clear(key, e, true)
    const made = add(e, topic, { from: e.at, to: null, moment: false })
    left.set(made, new Set(codes(e)))
    running.set(key, [...(running.get(key) ?? []), made])
  }
  const relief = (key: string, e: Event) => {
    // Older servers did not say what was over: everything.
    if (!codes(e).length) return finish(key, e.at)
    const found = clear(key, e)
    // The server knows of no other, so the end of what is left here was not noted.
    if (data(e).left === 0) finish(key, e.at, true)
    return found
  }
  for (const e of old) {
    const topic = TOPIC[e.kind] ?? 'other'
    const key = `${e.device_id ?? data(e).way}|${topic}`
    const end = (found = finish(key, e.at)) => {
      if (!found) add(e, topic, { from: e.at - (data(e).after_ms ?? 0), to: e.at, moment: false })
    }
    switch (e.kind) {
      case 'device.warning':
      case 'device.fault':
        trouble(key, e, topic)
        break
      case 'device.offline':
      case 'way.lost':
      case 'copy.lost':
        begin(key, e, topic)
        break
      case 'device.cleared':
      case 'device.recovered':
        end(relief(key, e))
        break
      case 'device.online':
      case 'way.back':
      case 'copy.back':
        end()
        break
      case 'way.unused':
        if (!finish(key, e.at, true)) add(e, topic, { from: e.at, to: e.at, moment: true })
        break
      case 'device.mode':
        if (e.severity === 'warning') {
          // From one kind of standstill to another: the first one is over.
          finish(key, e.at)
          begin(key, e, topic)
        } else if (!finish(key, e.at)) add(e, topic, { from: e.at, to: e.at, moment: true })
        break
      default:
        add(e, topic, { from: e.at, to: e.at, moment: true })
    }
  }
  return out.toReversed()
}

/**
 * `dark`: it was not over when the device was last heard, and nobody can tell now.
 * `unloaded`: it may be over, and its end is not here.
 */
export type Ending = 'lasts' | 'over' | 'dark' | 'unsure' | 'unloaded' | 'moment'
/** For these only the beginning is known. */
export const isEndless = (e: Ending) => e === 'unsure' || e === 'unloaded'

/** What is known now, to tell whether something without a recorded end lasts. */
export interface Present {
  /** Only of a device that is monitored. */
  status?: DeviceStatus
  copies?: CopyTarget[]
  /** The ways to devices that are lost. */
  ways?: string[]
}

/** Whether it is over. Without a recorded end, only what is known now can tell that it lasts. */
export function ending(x: Incident, present: Present): Ending {
  if (x.moment) return 'moment'
  if (x.blind) return 'unsure'
  if (x.to !== null) return 'over'
  if (x.apart && !beganWith(x, present)) return 'unloaded'
  return lasting(x, present)
}

/** Whether what lasts now is this one, and not the same thing that came back later. */
function beganWith({ event: e, from }: Incident, { status: s }: Present) {
  const mine = codes(e)
  switch (e.kind) {
    case 'device.fault':
    case 'device.warning': {
      const told = e.kind === 'device.fault' ? s?.told.faults : s?.told.warnings
      return !!told?.some((w) => mine.includes(w.code) && w.since < from + NEAR)
    }
    case 'device.offline':
      return s?.condition === 'offline' && s.since < from + NEAR
    default:
      return false
  }
}

function lasting(x: Incident, { status: s, copies, ways }: Present): Ending {
  const is = (lasts: boolean | undefined) => (lasts ? 'lasts' : 'unsure')
  switch (x.event.kind) {
    case 'copy.lost': {
      const state = copies?.find((t) => t.id === data(x.event).target)?.state
      return is(state === 'late' || state === 'failing')
    }
    case 'way.lost':
      return is(ways?.includes(data(x.event).way ?? ''))
    case 'device.fault':
    case 'device.warning': {
      const mine = codes(x.event)
      const told = x.event.kind === 'device.fault' ? s?.told.faults : s?.told.warnings
      if (!s || !told?.some((w) => mine.includes(w.code))) return 'unsure'
      // What somebody kept for the device was true when it last spoke, and that is all.
      const speaks = s.condition !== 'unknown' && s.condition !== 'offline'
      return speaks && s.diagnostics.some((d) => mine.includes(d.code)) ? 'lasts' : 'dark'
    }
    case 'device.offline':
      return is(s?.condition === 'offline')
    default:
      if (!s || !RESTS.includes(s.told.mode)) return 'unsure'
      return s.mode === 'unknown' ? 'dark' : 'lasts'
  }
}

/** The same thing happening to the same device again and again, newest first. */
export type Group = [Incident, ...Incident[]]

/** Whether two lines are about the same. After news every incident is a new object, and most say what they said before. */
export const isSame = (a: Group, b: Group) =>
  a.length === b.length &&
  a.every((x, i) => {
    const y = b[i]!
    return (
      x.event.id === y.event.id &&
      x.event.acknowledged_at === y.event.acknowledged_at &&
      x.open === y.open &&
      x.from === y.from &&
      x.to === y.to &&
      x.blind === y.blind
    )
  })

/**
 * What is known now about each incident of a line, as one text that stays the same as long as the
 * line would say the same. So a list asks once, and draws only the lines that changed.
 */
export function endingsOf(group: Group, ending: (x: Incident) => Ending, now: number) {
  const ends = group.map(ending)
  // How long something lasts is told in minutes, and the names of the days change at midnight.
  return [...ends, ends.includes('lasts') ? Math.floor(now / 60_000) : startOfDay(now)].join(' ')
}
export const endingsIn = (ends: string) => ends.split(' ').slice(0, -1) as Ending[]

/** Every change of a recipe has values of its own, so none of them hides behind another. */
const sameness = ({ event: e }: Incident) =>
  e.kind === 'data.recipe_changed'
    ? String(e.id)
    : [e.device_id, e.kind, data(e).way, data(e).field, ...codes(e)].join('|')

/** Puts repetitions together at the place of the newest one, when there are at least `least` of them. */
export function grouped(list: Incident[], least = 2): Group[] {
  const by = new Map<string, Incident[]>()
  const keys = list.map(sameness)
  for (const [i, x] of list.entries()) {
    const same = by.get(keys[i]!)
    if (same) same.push(x)
    else by.set(keys[i]!, [x])
  }
  return list.flatMap((x, i): Group[] => {
    const all = by.get(keys[i]!)!
    if (all.length < least) return [[x]]
    return all[0] === x ? [all as Group] : []
  })
}

const nextDay = (day: number) => {
  const d = new Date(day)
  return d.setDate(d.getDate() + 1)
}

/** The part of an incident that lies in one day. */
export interface Piece {
  x: Incident
  from: number
  to: number
  lane: number
}
export interface DayRow {
  day: number
  end: number
  /** In the order of time. */
  pieces: Piece[]
  lanes: number
}

const LANES = 4

/**
 * The last days with what happened in them, newest day first. Things of different devices that
 * are closer together than `apart` stand below each other; one device stays on its line.
 * `until` says how far something reaches.
 */
export function dayRows(
  list: Incident[],
  since: number,
  now: number,
  most: number,
  apart: number,
  until = (x: Incident) => x.to ?? now,
): DayRow[] {
  const rows: DayRow[] = []
  const old = list.toReversed()
  for (let day = startOfDay(now); rows.length < most && day >= startOfDay(since); day = startOfDay(day - 1)) {
    const end = nextDay(day)
    const used: { device: string | null; to: number }[] = []
    const pieces = old
      .filter((x) => x.from < end && until(x) >= day)
      .map((x) => ({ x, from: Math.max(day, x.from), to: Math.min(end, until(x)) }))
      .sort((a, b) => a.from - b.from)
      .map((p) => {
        const device = p.x.event.device_id
        let lane = used.findIndex((u) => u.device === device && u.to <= p.from)
        if (lane < 0) lane = used.findIndex((u) => u.to + apart <= p.from)
        if (lane < 0) lane = Math.min(used.length, LANES - 1)
        used[lane] = { device, to: p.to }
        return { ...p, lane }
      })
    rows.push({ day, end, pieces, lanes: Math.max(1, used.length) })
  }
  return rows
}
