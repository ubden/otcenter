import type { Entry } from '../../api/queries'
import type { DeviceClass, DeviceStatus } from '../../api/types'
import { fold } from '../../text'

/** Sizes of screens as people ask for them, in inches. */
export const SIZES = [
  { id: 's5', from: 0, to: 6 },
  { id: 's7', from: 6, to: 9 },
  { id: 's10', from: 9, to: 12 },
  { id: 's12', from: 12, to: 15 },
  { id: 's15', from: 15, to: 99 },
] as const
export type SizeId = (typeof SIZES)[number]['id']

export interface Filter {
  q: string
  vendor: string
  kind: DeviceClass | ''
  size: SizeId | ''
}
export const NO_FILTER: Filter = { q: '', vendor: '', kind: '', size: '' }

/** Letters and digits only: an order code is written with other spaces and dashes on every label. */
export const plain = (s: string | null | undefined) => fold(s ?? '').replace(/[^a-z0-9]/g, '')

/** What a model is found by. Folding the letters of the whole library takes longer than looking through it. */
const kept = new WeakMap<Entry, { text: string; code: string }>()
function wordsOf(e: Entry) {
  let own = kept.get(e)
  if (!own) {
    const { vendor, family, model } = e
    own = {
      text: fold(
        [vendor.name, ...vendor.former_names, family.name, model.name, model.order_code].filter(Boolean).join(' '),
      ),
      code: `${plain(model.order_code)} ${plain(model.name)}`,
    }
    kept.set(e, own)
  }
  return own
}

const INCHES = /(\d{1,2}(?:[.,]\d)?)\s*(?:["″”]|inch|inc)(?=\s|$)/

/** Tests a model against what was typed: words, parts of an order code, or a size such as 7". */
export function asked(q: string): (e: Entry) => boolean {
  let rest = fold(q).trim()
  const inches = rest.match(INCHES)
  if (inches) rest = rest.replace(INCHES, ' ').trim()
  const words = rest
    .split(/\s+/)
    .filter(Boolean)
    .map((w) => [w, plain(w)] as const)
  const whole = plain(rest)
  const wanted = inches && Number(inches[1]!.replace(',', '.'))
  return (e) => {
    const shown = e.model.screen?.inches ?? 0
    if (wanted && (Number.isInteger(wanted) ? Math.floor(shown) : shown) !== wanted) return false
    if (!words.length) return true
    const { text, code } = wordsOf(e)
    if (words.every(([w, bare]) => text.includes(w) || (bare.length > 2 && code.includes(bare)))) return true
    return whole.length > 3 && code.includes(whole)
  }
}

const sizeOf = (e: Entry) => SIZES.find((s) => e.model.screen && e.model.screen.inches < s.to)?.id

const tally = <K>(list: Entry[], key: (e: Entry) => K | undefined) => {
  const out = new Map<K, number>()
  for (const e of list) {
    const k = key(e)
    if (k !== undefined) out.set(k, (out.get(k) ?? 0) + 1)
  }
  return out
}

/** The models that pass, and what each choice of a filter would show beside the others. */
export function sift(entries: Entry[], f: Filter) {
  const hits = f.q.trim() ? entries.filter(asked(f.q)) : entries
  const vendor = (e: Entry) => !f.vendor || e.vendor.id === f.vendor
  const kind = (e: Entry) => !f.kind || e.family.class === f.kind
  const size = (e: Entry) => !f.size || sizeOf(e) === f.size
  const families = new Map<string, Entry[]>()
  let total = 0
  for (const e of hits) {
    if (!vendor(e) || !kind(e) || !size(e)) continue
    total++
    const list = families.get(e.family.id)
    if (list) list.push(e)
    else families.set(e.family.id, [e])
  }
  return {
    families: [...families.values()],
    total,
    vendors: tally(
      hits.filter((e) => kind(e) && size(e)),
      (e) => e.vendor.id,
    ),
    kinds: tally(
      hits.filter((e) => vendor(e) && size(e)),
      (e) => e.family.class,
    ),
    sizes: tally(
      hits.filter((e) => vendor(e) && kind(e)),
      sizeOf,
    ),
  }
}

/** For an order code the library does not have: the models whose code begins the same. */
export function nearest(entries: Entry[], q: string): Entry[] {
  const code = plain(q)
  if (code.length < 6 || !/\d/.test(code)) return []
  let best = Math.max(5, Math.ceil(code.length / 2))
  let out: Entry[] = []
  for (const e of entries) {
    const own = plain(e.model.order_code)
    let same = 0
    while (same < code.length && code[same] === own[same]) same++
    if (same < best) continue
    if (same > best) out = []
    best = same
    out.push(e)
  }
  return out.slice(0, 6)
}

/** The model a device means when it names itself; nothing when several would fit. */
export function recognise(entries: Entry[], id: DeviceStatus['identity'] | undefined): Entry | undefined {
  const only = (list: Entry[]) => (list.length === 1 ? list[0] : undefined)
  const code = plain(id?.order_code)
  const byCode = entries.filter((e) => {
    const own = plain(e.model.order_code)
    return Math.min(code.length, own.length) > 6 && (code.includes(own) || own.includes(code))
  })
  if (byCode.length) return only(byCode)
  const name = plain(id?.model)
  if (!/\d{3}/.test(name)) return undefined
  return only(entries.filter((e) => plain(e.model.name) === name || plain(e.vendor.name + e.model.name) === name))
}
