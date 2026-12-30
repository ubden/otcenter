import type { LineRow } from '../../../api/types'
import { common } from '../../../ui/diff'

const SEPARATORS = ['\t', ';', '|', ','] as const
/** So many lines tell what a file looks like. */
const SAMPLE = 200

/** The cells of one line; `undefined` when a quoted cell goes on in the next one. */
export function cellsOf(line: string, separator: string): string[] | undefined {
  if (!line.includes('"')) return line.split(separator)
  const out: string[] = []
  let at = 0
  while (at <= line.length) {
    if (line[at] === '"') {
      let cell = ''
      for (at++; ; at++) {
        if (at >= line.length) return undefined
        if (line[at] !== '"') cell += line[at]
        else if (line[at + 1] === '"') cell += line[at++]
        else break
      }
      const end = line.indexOf(separator, at + 1)
      const stop = end < 0 ? line.length : end
      out.push(cell + line.slice(at + 1, stop).trim())
      at = stop + 1
    } else {
      const end = line.indexOf(separator, at)
      const stop = end < 0 ? line.length : end
      out.push(line.slice(at, stop))
      at = stop + 1
    }
  }
  return out
}

/** Digits with what stands between them in numbers, dates and times. */
const isValue = (cell: string) => /\d/.test(cell) && /^[-+\d.,:/ %]+$/.test(cell.trim())
const isNumber = (cell: string) => /^[-+]?\d+([.,]\d+)*\s*%?$/.test(cell.trim())

export interface Form {
  separator: string
  /** The first line holds the names of the columns. */
  named: boolean
}

/** How a text is to be read as a table, or `undefined` when it is none. */
export function formOf(lines: string[]): Form | undefined {
  const sample = lines.filter((l) => l.trim()).slice(0, SAMPLE)
  if (sample.length < 2) return undefined
  for (const separator of SEPARATORS) {
    if (!sample[0]!.includes(separator)) continue
    const rows = sample.map((l) => cellsOf(l, separator))
    const width = rows[0]?.length ?? 0
    const fits = rows.filter((r) => r?.length === width).length
    if (width < 2 || fits < sample.length * 0.9) continue
    // "12,5" on every line is one number and not two.
    if (separator === ',' && width === 2 && rows.every((r) => r?.every((x) => /^[-+]?\d+$/.test(x.trim())))) continue
    const [first, ...rest] = rows as string[][]
    const named =
      first!.every((x, i) => (x.trim() ? !isValue(x) : i === width - 1)) &&
      first!.some((_, i) => rest.filter((r) => isValue(r?.[i] ?? '')).length * 2 >= rest.length)
    return { separator, named }
  }
  return undefined
}

export interface Column {
  /** Empty when the file does not name its columns. */
  name: string
  kind: 'same' | 'added' | 'removed'
  /** Numbers stand at the right. */
  number: boolean
  /** Letters of the longest cell. */
  width: number
}

export interface Line {
  kind: 'same' | 'added' | 'removed' | 'changed'
  /** Number of the line in the older and in the newer file. */
  old: number | null
  new: number | null
  cells: string[]
  /** What stood in the cells that differ, by the number of the column. */
  before?: Map<number, string>
}

export interface Sheet {
  columns: Column[]
  lines: Line[]
}

const WIDEST = 44
/** With more columns than this it is no table that anybody reads, and drawing it stops the browser. */
const MOST_COLUMNS = 256

/** A cell that a spreadsheet would calculate instead of showing it. Bounded, for lines of any length. */
const FORMULA = /(?:^|[\t;|,]) {0,8}"? {0,8}(?:= {0,8}[\w"'(+-]|@\w{1,30} {0,8}\(|[+-] {0,8}[a-z]\w{0,30} {0,8}[(|!])/i
export const hasFormula = (rows: LineRow[]) => rows.some((r) => r.kind !== 'removed' && FORMULA.test(r.text))

/** Two lines of a replaced stretch that are the same thing with other values. */
const alike = (a: string[], b: string[]) => a.filter((x, i) => x === b[i]).length * 2 >= Math.max(a.length, b.length)

/** Puts the lines of a replaced stretch together: first by what stands in front, then by their place. */
function* paired(gone: Line[], come: Line[]): Generator<[Line | undefined, Line | undefined]> {
  const key = (l: Line) => l.cells[0] ?? ''
  let [i, j] = [0, 0]
  const anchors = common(gone.map(key), come.map(key))
  for (const [x, y] of [...anchors, [gone.length, come.length] as const]) {
    const equal = x - i === y - j
    for (; equal && i < x; i++, j++) {
      if (alike(gone[i]!.cells, come[j]!.cells)) yield [gone[i], come[j]]
      else {
        yield [gone[i], undefined]
        yield [undefined, come[j]]
      }
    }
    for (; i < x; i++) yield [gone[i], undefined]
    for (; j < y; j++) yield [undefined, come[j]]
    if (x < gone.length && y < come.length) yield [gone[i++], come[j++]]
  }
}

/** A text, alone or with what changed in it, as a table. `undefined` when it is none. */
export function sheetOf(rows: LineRow[]): Sheet | undefined {
  if (rows.some((r) => r.kind === 'gap')) return undefined
  const own = rows.filter((r) => r.text.trim())
  const [older, newer] = [own.filter((r) => r.kind !== 'added'), own.filter((r) => r.kind !== 'removed')]
  const form = formOf((newer.length ? newer : older).map((r) => r.text))
  if (!form) return undefined
  const read = new Map<LineRow, string[]>()
  for (const r of own) {
    const cells = cellsOf(r.text.replace(/^\ufeff/, ''), form.separator)
    if (!cells || cells.length > MOST_COLUMNS) return undefined
    read.set(
      r,
      cells.map((x) => x.trim()),
    )
  }

  const names = form.named ? read.get(newer[0] ?? older[0]!)! : []
  const head = form.named && older[0] ? read.get(older[0])! : names
  const count = Math.max(names.length, ...newer.map((r) => read.get(r)!.length))
  const columns: Column[] = Array.from({ length: count }, (_, i) => ({
    name: names[i] ?? '',
    kind: 'same',
    number: false,
    width: 0,
  }))
  /** Where the cells of the older file stand now, when columns came or went. */
  let place: number[] | undefined
  if (form.named && head.join('\n') !== names.join('\n')) {
    const free = new Map(names.map((n, i) => [i, n]))
    const found = head.map((name) => {
      const at = [...free].find(([, n]) => n === name)?.[0]
      if (at !== undefined) free.delete(at)
      return at
    })
    const lost = found.filter((x) => x === undefined).length
    if (lost === head.length) return undefined
    // The same number of names, one of them written in another way: it is the same column.
    if (lost === free.size)
      place = head.map((_, i) => found[i] ?? [...free.keys()][found.slice(0, i).filter((x) => x === undefined).length]!)
    else {
      for (const i of free.keys()) columns[i]!.kind = 'added'
      place = found.map((at, i) => {
        if (at !== undefined) return at
        columns.push({ name: head[i]!, kind: 'removed', number: false, width: 0 })
        return columns.length - 1
      })
    }
  }

  const line = (r: LineRow): Line => {
    let cells = read.get(r)!
    if (place && r.kind === 'removed') {
      const moved: string[] = []
      cells.forEach((x, i) => {
        moved[place[i] ?? i] = x
      })
      cells = Array.from({ length: columns.length }, (_, i) => moved[i] ?? '')
    }
    return { kind: r.kind as Line['kind'], old: r.old, new: r.new, cells }
  }
  const lines: Line[] = []
  let [gone, come]: [Line[], Line[]] = [[], []]
  const settle = () => {
    for (const [a, b] of paired(gone, come)) {
      if (!a || !b) {
        lines.push((a ?? b)!)
        continue
      }
      const before = new Map<number, string>()
      columns.forEach((c, i) => {
        const [x, y] = [a.cells[i] ?? '', b.cells[i] ?? '']
        if (c.kind === 'same' && x !== y) before.set(i, x)
      })
      const cells = columns.map((c, i) => (c.kind === 'removed' ? a.cells[i] : b.cells[i]) ?? '')
      lines.push({ ...b, old: a.old, cells, kind: before.size ? 'changed' : 'same', ...(before.size && { before }) })
    }
    gone = []
    come = []
  }
  for (const r of own) {
    if (form.named && (r === older[0] || r === newer[0])) continue
    if (r.kind === 'removed') gone.push(line(r))
    else if (r.kind === 'added') come.push(line(r))
    else {
      settle()
      lines.push(line(r))
    }
  }
  settle()

  columns.forEach((c, i) => {
    let [filled, numbers, width] = [0, 0, c.name.length]
    for (const l of lines) {
      const [cell, before] = [l.cells[i] ?? '', l.before?.get(i)]
      if (cell) filled++
      if (isNumber(cell)) numbers++
      width = Math.max(width, cell.length + (before === undefined ? 0 : before.length + 3))
    }
    c.number = filled > 0 && numbers * 5 >= filled * 4
    c.width = Math.min(WIDEST, Math.max(4, width))
  })
  return { columns, lines }
}

/** What people call a line: its first word, or else what stands in front. */
export const nameOf = (l: Line) => l.cells.find((x) => /\p{L}/u.test(x)) ?? l.cells[0] ?? ''

/** One value that is another one now. */
export interface CellChange {
  line: string
  /** Empty when the file does not name its columns. */
  column: string
  /** Counted from 1. */
  place: number
  /** Nothing else stands in the line, so the column needs no name. */
  only: boolean
  from: string
  to: string
}

export interface Told {
  cells: CellChange[]
  added: string[]
  removed: string[]
  columns: Column[]
}

/** What is different, to be said in words. */
export function told({ columns, lines }: Sheet): Told {
  const cells = lines.flatMap((l) =>
    [...(l.before ?? [])].map(([i, from]) => ({
      line: nameOf(l),
      column: columns[i]!.name,
      place: i + 1,
      only: columns.length === 2,
      from,
      to: l.cells[i] ?? '',
    })),
  )
  const names = (kind: Line['kind']) => lines.filter((l) => l.kind === kind).map(nameOf)
  return { cells, added: names('added'), removed: names('removed'), columns: columns.filter((c) => c.kind !== 'same') }
}

/** A row of the drawn table: a line, or how many equal ones were left out. */
export type Row = Line | { kind: 'gap'; count: number }

/** Keeps the changed lines and `around` equal ones beside them. */
export const shortened = (lines: Line[], around = 2): Row[] => near(lines, around, (count) => ({ kind: 'gap', count }))
/** The same for a text that is no table. */
export const nearLines = (rows: LineRow[], around = 3): LineRow[] =>
  near(rows, around, (count) => ({ kind: 'gap', old: null, new: null, text: '', count }))

function near<T extends { kind: string }, G>(lines: T[], around: number, gap: (count: number) => G): (T | G)[] {
  const kept = new Uint8Array(lines.length)
  lines.forEach((l, i) => {
    if (l.kind !== 'same') kept.fill(1, Math.max(0, i - around), i + around + 1)
  })
  const out: (T | G)[] = []
  let left = 0
  const close = () => {
    if (left) out.push(gap(left))
    left = 0
  }
  lines.forEach((l, i) => {
    if (!kept[i]) left++
    else {
      close()
      out.push(l)
    }
  })
  close()
  return out
}

/** The rows to draw for what is in sight, with some more above and below. */
export function inSight(top: number, height: number, row: number, count: number, more = 12): [number, number] {
  const from = Math.max(0, Math.floor(top / row) - more)
  return [Math.min(from, count), Math.min(count, Math.ceil((top + height) / row) + more)]
}
