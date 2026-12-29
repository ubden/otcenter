import { useEffect, useMemo, useRef, useState } from 'react'
import { api } from '../../api/client'
import { useChange, usePlacements } from '../../api/queries'
import type { Placement } from '../../api/types'
import { useStable } from './useStable'

const same = (a: Placement, b: Placement) => a.area_id === b.area_id && a.device_id === b.device_id
/** `over` wins; a place without coordinates is no place. */
const merge = (list: Placement[], over: Placement[]) =>
  over.length
    ? [...list.filter((p) => !over.some((o) => same(o, p))), ...over].filter((p) => p.x != null && p.y != null)
    : list

/** Moves on the plan can be taken back this many times. */
const REMEMBERED = 50
/** Steps with the arrow keys that follow each other this fast are one move, in ms. */
const PAUSE = 450

/**
 * Puts devices on the plan, moves them and takes them off, and remembers how it was before.
 * A move shows at once; until the server has all moves, its answers do not undo the later ones.
 */
export function usePlacing() {
  const stored = usePlacements().data
  const save = useChange((list: Placement[]) => api('POST', '/placements', list), 'placements')
  const [drafts, setDrafts] = useState<Placement[]>([])
  const [said, setSaid] = useState<{ text: string }>()
  const placements = useMemo(() => stored && merge(stored, drafts), [stored, drafts])

  const before = useRef<Placement[][]>([])
  const burst = useRef<{ list: Placement[]; old: Placement[]; timer: number }>(undefined)
  const queue = useRef({ last: Promise.resolve(), waiting: 0 })

  /** One after the other, so that the last move is also the last one the server gets. */
  const send = (list: Placement[], old?: Placement[]) => {
    const q = queue.current
    q.waiting++
    q.last = q.last
      .then(() => save.mutateAsync(list))
      .catch(() => {
        // What the server refused has not moved and cannot be taken back.
        before.current = before.current.filter((b) => b !== old)
        setSaid(undefined)
      })
      .then(() => {
        if (--q.waiting === 0 && !burst.current) setDrafts([])
      })
  }
  const flush = () => {
    if (!burst.current) return
    clearTimeout(burst.current.timer)
    const { list, old } = burst.current
    burst.current = undefined
    send(list, old)
  }
  const leave = useStable(flush)
  useEffect(() => leave, [leave])

  const show = (list: Placement[]) => setDrafts((all) => [...all.filter((o) => !list.some((p) => same(o, p))), ...list])
  const remember = (list: Placement[]) => {
    const old = list.map((p) => placements?.find((o) => same(o, p)) ?? { ...p, x: null, y: null })
    before.current = [...before.current.slice(1 - REMEMBERED), old]
    return old
  }

  const put = (list: Placement[], text: string) => {
    flush()
    const old = remember(list)
    show(list)
    setSaid({ text })
    send(list, old)
  }

  /** One of many small moves of the same devices. Together they are one move. */
  const step = (list: Placement[], dx: number, dy: number, text: string) => {
    const going = burst.current
    const goesOn = going?.list.length === list.length && list.every((p, i) => same(p, going.list[i]!))
    if (goesOn) clearTimeout(going.timer)
    else flush()
    const old = goesOn ? going.old : remember(list)
    // Keys can be faster than the drawing, so a step starts where the last one ended.
    const moved = (goesOn ? going.list : list).map((p) => ({ ...p, x: (p.x ?? 0) + dx, y: (p.y ?? 0) + dy }))
    burst.current = { list: moved, old, timer: window.setTimeout(leave, PAUSE) }
    show(moved)
    setSaid({ text })
  }

  const undo = () => {
    flush()
    const last = before.current.pop()
    setSaid(undefined)
    if (!last) return
    show(last)
    send(last)
  }

  return { placements, put, step, undo, said, forget: () => setSaid(undefined), error: save.error }
}
