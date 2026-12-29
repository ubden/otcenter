import type { Element, LineRow, RowKind, Rung } from '../api/types'

/** Beyond this many comparisons only the common beginning and end are found. */
const LIMIT = 60_000

/** Pairs of positions with equal entries, in the order of both lists, as many as possible. */
export function common(a: string[], b: string[]): [number, number][] {
  let start = 0
  while (start < a.length && start < b.length && a[start] === b[start]) start++
  let end = 0
  while (end < a.length - start && end < b.length - start && a.at(-1 - end) === b.at(-1 - end)) end++
  const pairs: [number, number][] = Array.from({ length: start }, (_, i) => [i, i])
  const n = a.length - start - end
  const m = b.length - start - end
  if (n && m && n * m <= LIMIT) {
    // Longest common subsequence of what is left in the middle
    const best = new Uint16Array((n + 1) * (m + 1))
    const at = (i: number, j: number) => i * (m + 1) + j
    for (let i = n - 1; i >= 0; i--)
      for (let j = m - 1; j >= 0; j--)
        best[at(i, j)] =
          a[start + i] === b[start + j]
            ? best[at(i + 1, j + 1)]! + 1
            : Math.max(best[at(i + 1, j)]!, best[at(i, j + 1)]!)
    for (let i = 0, j = 0; i < n && j < m; ) {
      if (a[start + i] === b[start + j]) pairs.push([start + i++, start + j++])
      else if (best[at(i + 1, j)]! >= best[at(i, j + 1)]!) i++
      else j++
    }
  }
  for (let k = end; k > 0; k--) pairs.push([a.length - k, b.length - k])
  return pairs
}

const tokens = (line: string) => line.match(/[\p{L}\p{N}_]+(?:\.\d+)*|\s+|[^\p{L}\p{N}_\s]/gu) ?? []
const weight = (list: string[]) => list.reduce((n, x) => n + (x.trim() ? x.length : 0), 0)

export interface Piece {
  text: string
  changed: boolean
}

function pieces(list: string[], same: Set<number>): Piece[] {
  const out: Piece[] = []
  const altered = (i: number) => i >= 0 && i < list.length && !same.has(i)
  list.forEach((text, i) => {
    // A blank is marked between two changed words, or when nothing but the blank changed.
    const around = altered(i - 1)
    const changed = text.trim() ? altered(i) : around === altered(i + 1) && (around || altered(i))
    const last = out.at(-1)
    if (last?.changed === changed) last.text += text
    else out.push({ text, changed })
  })
  return out
}

/** The words in which two lines differ; `undefined` when they have too little in common. */
export function words(before: string, after: string): [Piece[], Piece[]] | undefined {
  const [a, b] = [tokens(before), tokens(after)]
  const pairs = common(a, b)
  const kept = weight(pairs.map(([i]) => a[i]!))
  if (kept * 3 < Math.max(weight(a), weight(b))) return undefined
  return [pieces(a, new Set(pairs.map((p) => p[0]))), pieces(b, new Set(pairs.map((p) => p[1])))]
}

/** Longer replaced stretches are read as a whole, not word by word. */
const PAIRED = 400

/** For the lines of every replaced stretch: their pieces with the changed words marked. */
export function changedWords(rows: LineRow[]) {
  const out = new Map<LineRow, Piece[]>()
  for (let i = 0; i < rows.length; i++) {
    if (rows[i]!.kind !== 'removed') continue
    let added = i
    while (rows[added]?.kind === 'removed') added++
    let end = added
    while (rows[end]?.kind === 'added') end++
    if (added - i <= PAIRED && end - added <= PAIRED) {
      let from = added
      const equal = added - i === end - added
      for (let k = i; k < added; k++) {
        // Lines keep their order; without equal numbers the next similar line is the partner.
        for (let j = from; j < (equal ? from + 1 : end); j++) {
          const found = words(rows[k]!.text, rows[j]!.text)
          if (found) {
            out.set(rows[k]!, found[0])
            out.set(rows[j]!, found[1])
          }
          if (found || equal) {
            from = j + 1
            break
          }
        }
      }
    }
    i = end - 1
  }
  return out
}

export type Instruction = Extract<Element, { type: 'instruction' }>

export function* leaves(series: Element[]): Generator<Instruction> {
  for (const e of series) {
    if (e.type === 'instruction') yield e
    else for (const b of e.branches) yield* leaves(b)
  }
}

export const signature = (e: Instruction) => `${e.op}(${e.args.join(',')})`

/** Changed instructions of a rung, with the operands that differ. No operands: all of it is new or gone. */
export type Marks = Map<Instruction, Set<number>>

/** What two states of a rung do not have in common, for each of them. */
export function rungMarks(before: Rung, after: Rung): [Marks, Marks] {
  const [a, b] = [[...leaves(before.series)], [...leaves(after.series)]]
  const pairs = common(a.map(signature), b.map(signature))
  const marks: [Marks, Marks] = [new Map(), new Map()]
  let [i, j] = [0, 0]
  for (const [x, y] of [...pairs, [a.length, b.length] as [number, number]]) {
    const [gone, come] = [a.slice(i, x), b.slice(j, y)]
    for (const e of gone) marks[0].set(e, new Set())
    for (const e of come) marks[1].set(e, new Set())
    gone.forEach((e, k) => {
      const other = come[k]
      if (other?.op !== e.op || e.shape !== 'box') return
      const differs = new Set(
        Array.from({ length: Math.max(e.args.length, other.args.length) }, (_, n) => n).filter(
          (n) => e.args[n] !== other.args[n],
        ),
      )
      marks[0].set(e, differs)
      marks[1].set(other, differs)
    })
    ;[i, j] = [x + 1, y + 1]
  }
  return marks
}

/** Where the changed stretches of a text begin: `start` counts them, `before` those above a row. */
export function changeStarts(rows: { kind: RowKind }[]) {
  const quiet = (r: { kind: RowKind } | undefined) => !r || r.kind === 'same' || r.kind === 'gap'
  let count = 0
  return rows.map((r, i) => {
    const row = { before: count, start: !quiet(r) && quiet(rows[i - 1]) ? count : undefined }
    if (row.start !== undefined) count++
    return row
  })
}
