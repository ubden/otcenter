import type { ChangeKind, ComparedFile, VersionDetail } from '../../../api/types'
import { matches } from '../../../text'

/** A file of a version with its texts, whether it is compared or only shown. */
export interface Item {
  path: string
  format: string
  kind?: ChangeKind
  logic?: boolean | null
  protected: boolean
  size: number | null
  oldSize?: number | null
  texts: { path: string; kind?: ChangeKind }[]
}

export const comparedItems = (files: ComparedFile[]): Item[] =>
  files.map((f) => ({ ...f, size: f.new_size, oldSize: f.old_size }))

/** Collects a list by the key of its members, in the order of their first one. */
export function groups<K, T>(list: T[], key: (x: T) => K) {
  const out = new Map<K, T[]>()
  for (const x of list) {
    const k = key(x)
    const own = out.get(k)
    if (own) own.push(x)
    else out.set(k, [x])
  }
  return out
}

export function storedItems({ files, texts }: VersionDetail): Item[] {
  const byFile = groups(texts, (x) => x.file)
  return files.map((f) => ({ ...f, texts: (byFile.get(f.path) ?? []).map((x) => ({ path: x.path })) }))
}

/** One place that can be opened: a text, or a file that has none. */
export interface Leaf {
  item: Item
  text?: string
  kind?: ChangeKind
  folder: string
  name: string
}

export type TreeRow = { type: 'file'; item: Item } | { type: 'folder'; name: string; inner: boolean } | LeafRow
export type LeafRow = { type: 'leaf'; leaf: Leaf; inner: boolean; index: number }

function split(path: string): [string, string] {
  const at = path.lastIndexOf('/') + 1
  return [path.slice(0, Math.max(0, at - 1)), path.slice(at)]
}

/** Everything that can be opened, in the order of the list. */
export function leavesOf(items: Item[]): Leaf[] {
  return items.flatMap((item) => {
    // A file with one text is that text, so it gets one row.
    if (item.texts.length < 2) {
      const [folder, name] = split(item.path)
      return [{ item, text: item.texts[0]?.path, kind: item.kind, folder, name }]
    }
    return item.texts.map((x) => {
      const [folder, name] = split(x.path)
      return { item, text: x.path, kind: x.kind, folder, name }
    })
  })
}

/** The rows of the list: files with several texts and folders stand above what belongs to them. */
export function treeRows(leaves: Leaf[], query: string): TreeRow[] {
  const rows: TreeRow[] = []
  let above: Leaf | undefined
  leaves.forEach((leaf, index) => {
    if (query && !matches(query, leaf.item.path, leaf.text)) return
    const inner = leaf.item.texts.length > 1
    if (inner && above?.item !== leaf.item) rows.push({ type: 'file', item: leaf.item })
    const known = above && above.folder === leaf.folder && (!inner || above.item === leaf.item)
    if (leaf.folder && !known) rows.push({ type: 'folder', name: leaf.folder, inner })
    rows.push({ type: 'leaf', leaf, inner, index })
    above = leaf
  })
  return rows
}
