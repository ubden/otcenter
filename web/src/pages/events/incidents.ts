import type { DeviceStatus, Event } from '../../api/types'
import type { Shown } from '../../ui/device'
import { startOfDay } from '../log/days'

export const TOPICS = ['fault', 'link', 'mode', 'program', 'backup', 'identity', 'other'] as const
export type Topic = (typeof TOPICS)[number]

const TOPIC: Record<string, Topic> = {
  'device.fault': 'fault',
  'device.recovered': 'fault',
  'device.offline': 'link',
  'device.online': 'link',
  'way.lost': 'link',
  'way.back': 'link',
  'device.mode': 'mode',
  'program.changed': 'program',
  'program.replaced': 'program',
  'program.maybe_replaced': 'program',
  'project.changed': 'program',
  'load.done': 'program',
  'load.failed': 'program',
  'load.returned': 'program',
  'load.unknown': 'program',
  'backup.failed': 'backup',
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
  /** Has no duration, such as a changed program. */
  moment: boolean
  /** Nobody has said yet that they saw it. */
  open: boolean
}

export const eventMark = (e: Event): Shown =>
  e.kind === 'device.offline' || e.kind === 'way.lost'
    ? 'offline'
    : e.severity === 'fault'
      ? 'fault'
      : e.severity === 'warning'
        ? 'warning'
        : 'ok'

const data = (e: Event) =>
  (e.data ?? {}) as { after_ms?: number; findings?: { code: string }[]; field?: string; way?: string }

/** One check can report "answers again" and "has a fault" together. */
const SAME_CHECK = 2000

/** Joins the beginning and the end of what the server reports as two events. Both lists are newest first. */
export function incidents(events: Event[]): Incident[] {
  const old = events.toReversed()
  const running = new Map<string, Incident[]>()
  const out: Incident[] = []
  const add = (e: Event, topic: Topic, span: Pick<Incident, 'from' | 'to' | 'moment'>) => {
    const made = { event: e, topic, open: !e.acknowledged_at && e.severity !== 'info', ...span }
    out.push(made)
    return made
  }
  const begin = (key: string, e: Event, topic: Topic) => {
    const made = add(e, topic, { from: e.at, to: null, moment: false })
    running.set(key, [...(running.get(key) ?? []), made])
  }
  const finish = (key: string, at: number) => {
    const list = running.get(key) ?? []
    for (const x of list) x.to = at
    running.delete(key)
    return list.length > 0
  }
  for (const [i, e] of old.entries()) {
    const topic = TOPIC[e.kind] ?? 'other'
    const key = `${e.device_id ?? data(e).way}|${topic}`
    const end = () => {
      if (!finish(key, e.at)) add(e, topic, { from: e.at - (data(e).after_ms ?? 0), to: e.at, moment: false })
    }
    switch (e.kind) {
      case 'device.fault':
      case 'device.offline':
      case 'way.lost':
        begin(key, e, topic)
        break
      case 'device.recovered':
      case 'way.back':
        end()
        break
      case 'device.online': {
        end()
        const next = old.slice(i + 1).find((x) => x.device_id === e.device_id)
        const again = next?.kind === 'device.fault' && next.at - e.at < SAME_CHECK
        if (!again) finish(`${e.device_id}|fault`, e.at)
        break
      }
      case 'device.mode':
        if (e.severity === 'warning') begin(key, e, topic)
        else if (!finish(key, e.at)) add(e, topic, { from: e.at, to: e.at, moment: true })
        break
      default:
        add(e, topic, { from: e.at, to: e.at, moment: true })
    }
  }
  return out.toReversed()
}

export type Ending = 'lasts' | 'over' | 'unsure' | 'moment'

/** Whether it is over. Without a recorded end, only the device itself can tell that it lasts. */
export function ending(x: Incident, s: DeviceStatus | undefined): Ending {
  if (x.moment) return 'moment'
  if (x.to !== null) return 'over'
  const lasts =
    x.topic === 'link'
      ? s?.condition === 'offline'
      : x.topic === 'fault'
        ? s?.condition === 'fault'
        : s?.mode === 'stop' || s?.mode === 'program' || s?.mode === 'pause'
  return lasts ? 'lasts' : 'unsure'
}

/** The same thing happening to the same device again and again, newest first. */
export type Group = [Incident, ...Incident[]]

const sameness = ({ event: e }: Incident) =>
  [e.device_id, e.kind, data(e).way, data(e).field, ...(data(e).findings ?? []).map((f) => f.code)].join('|')

/** Puts repetitions together at the place of the newest one, when there are at least `least` of them. */
export function grouped(list: Incident[], least = 2): Group[] {
  const by = new Map<string, Incident[]>()
  for (const x of list) by.set(sameness(x), [...(by.get(sameness(x)) ?? []), x])
  return list.flatMap((x): Group[] => {
    const all = by.get(sameness(x))!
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
 */
export function dayRows(list: Incident[], since: number, now: number, most: number, apart: number): DayRow[] {
  const rows: DayRow[] = []
  const old = list.toReversed()
  for (let day = startOfDay(now); rows.length < most && day >= startOfDay(since); day = startOfDay(day - 1)) {
    const end = nextDay(day)
    const used: { device: string | null; to: number }[] = []
    const pieces = old
      .filter((x) => x.from < end && (x.to ?? now) >= day)
      .map((x) => ({ x, from: Math.max(day, x.from), to: Math.min(end, x.to ?? now) }))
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
