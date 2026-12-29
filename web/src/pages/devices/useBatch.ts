import { useCallback, useRef, useState } from 'react'
import { api } from '../../api/client'
import { queryClient } from '../../api/queries'

export type Task = 'check' | 'backup'

interface State {
  /** Requests that wait or are on their way, see `keyOf`. */
  busy: ReadonlySet<string>
  failed: ReadonlyMap<string, unknown>
  done: number
  total: number
}

export const keyOf = (task: Task, id: string) => `${task}/${id}`

const IDLE: State = { busy: new Set(), failed: new Map(), done: 0, total: 0 }
/** Requests at the same time: a check of many devices must not flood the network of the plant. */
const LANES = 2

/** Starts a check or a backup for one or several devices, two requests at a time. */
export function useBatch() {
  const [state, setState] = useState(IDLE)
  const queue = useRef<{ task: Task; id: string }[]>([])
  const lanes = useRef(0)

  const lane = useCallback(async () => {
    lanes.current++
    for (let next = queue.current.shift(); next; next = queue.current.shift()) {
      const { task, id } = next
      let failure: unknown
      try {
        await api('POST', `/devices/${id}/${task}`, task === 'backup' ? {} : undefined)
      } catch (e) {
        failure = e
      }
      for (const key of task === 'check' ? ['status', 'samples'] : ['jobs']) {
        queryClient.invalidateQueries({ queryKey: [key] })
      }
      setState((old) => {
        const busy = new Set(old.busy)
        busy.delete(keyOf(task, id))
        const failed = new Map(old.failed)
        if (failure) failed.set(id, failure)
        return { ...old, busy, failed, done: old.done + 1 }
      })
    }
    lanes.current--
  }, [])

  const run = useCallback(
    (task: Task, wanted: string[]) => {
      const ids = wanted.filter((id) => !queue.current.some((x) => x.task === task && x.id === id))
      setState((old) => ({
        busy: new Set([...old.busy, ...ids.map((id) => keyOf(task, id))]),
        failed: new Map([...old.failed].filter(([id]) => !ids.includes(id))),
        // A new round counts from the beginning.
        done: old.busy.size ? old.done : 0,
        total: (old.busy.size ? old.total : 0) + ids.length,
      }))
      queue.current.push(...ids.map((id) => ({ task, id })))
      while (lanes.current < LANES && queue.current.length) lane()
    },
    [lane],
  )
  return { ...state, run }
}
