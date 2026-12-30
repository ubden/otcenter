import type { LineRow, TextView } from '../api/types'
import type { Program } from './recorded'
import { missing } from './refusal'

const row = (kind: LineRow['kind'], old: number | null, now: number | null, text: string, count = 1): LineRow => ({
  kind,
  old,
  new: now,
  text,
  count,
})
const lines = (rows: LineRow[]): TextView => ({ type: 'lines', rows, truncated: false })

/** Puts back what was left out between the changes. Only such parts are recorded. */
function whole(short: TextView, text: string): TextView {
  if (short.type !== 'lines') return short
  const all = text.split('\n')
  let [old, now] = [0, 0]
  const rows = short.rows.flatMap((r) => {
    if (r.kind !== 'gap') {
      old = r.old ?? old
      now = r.new ?? now
      return [r]
    }
    return Array.from({ length: r.count }, () => row('same', ++old, ++now, all[now - 1] ?? ''))
  })
  return lines(rows)
}

export interface Wish {
  file: string
  path: string
  /** Also the lines that are the same in both. */
  full: boolean
}

/** A text of a version, alone or beside the one of an older version. */
export function textOf(
  book: Program,
  content: string,
  older: string | undefined,
  { file, path, full }: Wish,
): TextView {
  const part = (id: string) => {
    const t = book.details[id]?.texts.find((x) => x.file === file && x.path === path)
    return t && book.parts[t.part]
  }
  const text = part(content)
  const change = older && book.texts[`${content}/${older}/${file}/${path}`]
  if (change !== undefined && change !== '') {
    const view = book.parts[change] as TextView
    return full && typeof text === 'string' ? whole(view, text) : view
  }
  if (text === undefined) throw missing('text')
  if (typeof text !== 'string') return text
  const all = text.split('\n')
  if (older && !full) return lines([row('gap', null, null, '', all.length)])
  return lines(all.map((line, i) => row('same', older ? i + 1 : null, i + 1, line)))
}
