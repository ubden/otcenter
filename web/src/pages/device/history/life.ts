import type { ChangeKind, Stream, Version, VersionDetail } from '../../../api/types'
import { leavesOf, storedItems } from './parts'

/**
 * What a version means for the program: `logic` changed for certain, `same` for certain,
 * `open` when files came, went or could not be compared.
 */
export type Nature = 'first' | 'logic' | 'same' | 'open'

export function natureOf({ changes: { files, total } }: Version): Nature {
  if (!total) return 'first'
  if (files.some((f) => f.logic)) return 'logic'
  // Only claim it when every changed file could be compared.
  return total === files.length && files.every((f) => f.logic === false) ? 'same' : 'open'
}

export interface Moment {
  v: Version
  nature: Nature
  /** The version before it in the same line. */
  previous?: Version
  /** When the next version of its line replaced it. */
  until?: number
  /** An older version with exactly the same files. */
  same?: Version
}

/** The versions with what their neighbours tell about them, in the given order: newest first. */
export function momentsOf(versions: Version[]): Moment[] {
  const next = new Map<Stream, Moment>()
  const out = versions.map((v): Moment => {
    const m: Moment = { v, nature: natureOf(v) }
    const later = next.get(v.stream)
    if (later) {
      later.previous = v
      m.until = later.v.at
    }
    next.set(v.stream, m)
    return m
  })
  const known = new Map<string, Version>()
  for (const m of out.toReversed()) {
    const key = `${m.v.stream} ${m.v.content_hash}`
    m.same = known.get(key)
    if (!m.same) known.set(key, m.v)
  }
  return out
}

export const newestOf = (versions: Version[], stream: Stream) => versions.find((v) => v.stream === stream)

/** The version that was approved last: the one the plant is supposed to run. */
export const approvedOf = (versions: Version[], stream: Stream) =>
  versions
    .filter((v) => v.stream === stream && v.approved_at != null)
    .reduce<Version | undefined>((a, b) => (a && a.approved_at! >= b.approved_at! ? a : b), undefined)

/** Days for a short history, months for a long one. */
const LONG = 60 * 86_400_000

export interface Period {
  key: string
  at: number
  unit: 'day' | 'month'
  list: Moment[]
}

export function periodsOf(moments: Moment[]): Period[] {
  const [first, last] = [moments[0], moments.at(-1)]
  const unit = first && last && first.v.at - last.v.at > LONG ? 'month' : 'day'
  const out: Period[] = []
  for (const m of moments) {
    const d = new Date(m.v.at)
    const key = `${d.getFullYear()}-${d.getMonth()}${unit === 'day' ? `-${d.getDate()}` : ''}`
    if (out.at(-1)?.key === key) out.at(-1)!.list.push(m)
    else out.push({ key, at: m.v.at, unit, list: [m] })
  }
  return out
}

/** The versions that are listed now, by their places among all of them. */
export interface Listed {
  from: number
  to: number
}

/** So many versions are listed at once; more on request. */
export const PART = 40
/** Some newer ones stand above a version that was asked for. */
const ABOVE = 10

/**
 * What is listed so that the version at `at` is among it. A device can have thousands, so
 * the way to an old one does not go through all that came after it.
 */
export function listedWith(at: number, now: Listed): Listed {
  // A new object also for the same places: the page goes there again when it is drawn.
  if (at >= now.from && at < now.to) return { ...now }
  const from = at < PART ? 0 : at - ABOVE
  return { from, to: from + PART }
}

/** The periods with only those of their versions that are listed. */
export function cut(periods: Period[], { from, to }: Listed): Period[] {
  let index = 0
  return periods.flatMap((p) => {
    const list = p.list.slice(Math.max(0, from - index), Math.max(0, to - index))
    index += p.list.length
    return list.length ? [{ ...p, list }] : []
  })
}

/** A place in the program: a file, or a text inside a file that holds several. */
const keyOf = (file: string, text?: string) => (text ? `${file}\n${text}` : file)
/** Short name of a place, such as `FC1` for `blocks/FC1.mc7`. A file of its own keeps its ending. */
export function shortName(key: string) {
  const path = key.split('\n').at(-1)!
  const name = path.slice(path.lastIndexOf('/') + 1)
  const dot = name.lastIndexOf('.')
  return dot > 0 && key !== name ? name.slice(0, dot) : name
}

export interface Places {
  /** Every place that exists or existed, always in the same order. */
  keys: string[]
  index: Map<string, number>
  /** Files that hold several texts, with their places. */
  inside: Map<string, string[]>
}

/** The program as a row of places, so that the same block stands in the same column of every version. */
export function placesOf(newest: VersionDetail, versions: Version[]): Places {
  const inside = new Map<string, string[]>()
  const keys = new Set<string>()
  for (const leaf of leavesOf(storedItems(newest))) {
    const several = leaf.item.texts.length > 1
    const key = keyOf(leaf.item.path, several ? leaf.text : undefined)
    keys.add(key)
    if (!several) continue
    const own = inside.get(leaf.item.path)
    if (own) own.push(key)
    else inside.set(leaf.item.path, [key])
  }
  for (const v of versions)
    if (v.stream === newest.version.stream) for (const f of v.changes.files) if (!inside.has(f.path)) keys.add(f.path)
  const sorted = [...keys].sort(new Intl.Collator('en', { numeric: true }).compare)
  return { keys: sorted, index: new Map(sorted.map((k, i) => [k, i])), inside }
}

export interface Touched {
  key: string
  kind: ChangeKind
  /** The program itself changed there; `null` when that is not known. */
  logic: boolean | null
}

/** The places a version changed. Texts inside a file are only known after a comparison. */
export function touchedBy(
  changed: { path: string; kind: ChangeKind; logic: boolean | null; texts?: { path: string; kind: ChangeKind }[] }[],
  places: Places | undefined,
): Touched[] {
  return changed.flatMap(({ path, kind, logic, texts }): Touched[] => {
    const inner = places?.inside.get(path)
    if (!inner) return [{ key: path, kind, logic }]
    if (texts?.length) return texts.map((x) => ({ key: keyOf(path, x.path), kind: x.kind, logic }))
    return kind === 'changed' ? [{ key: path, kind, logic }] : inner.map((key) => ({ key, kind, logic }))
  })
}
