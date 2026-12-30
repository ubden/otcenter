import { useEffect, useState } from 'react'
import { askAgain } from './again'
import { missed } from './gaps'
import { FOLLOWED, gather } from './gather'
import { keptJobs, keptStates } from './kept'
import { fromOthers } from './marking'
import { queryClient } from './queries'
import type { DeviceStatus, Event, Job, Live } from './types'

type Listener = (e: Event) => void
const listeners = new Set<Listener>()

/** Calls back for every event the server reports. */
export function useEventFeed(listener: Listener) {
  useEffect(() => {
    listeners.add(listener)
    return () => void listeners.delete(listener)
  }, [listener])
}

/** Shows what the messages tell. */
export function apply(messages: Live[]) {
  const { statuses, jobs, events, stale, resync } = gather(fromOthers(queryClient, messages))
  if (statuses.size) queryClient.setQueryData<DeviceStatus[]>(['status'], (old) => keptStates.hear(old, statuses))
  if (jobs.size) queryClient.setQueryData<Job[]>(['jobs'], (old) => keptJobs.hear(old, jobs))
  if (resync || messages.some((m) => m.type === 'inventory')) missed()
  if (resync) askAgain(queryClient)
  else for (const queryKey of stale) askAgain(queryClient, queryKey)
  if (!resync && messages.some((m) => m.type === 'update')) askAgain(queryClient, ['update'])
  for (const e of events) for (const l of listeners) l(e)
}

/** Milliseconds. The first message after a pause is shown at once. */
const PACE = 300
const waiting: Live[] = []
let shownAt = 0

function hear(m: Live) {
  // The first one that waits takes the later ones along.
  if (waiting.push(m) > 1) return
  const show = () => {
    shownAt = performance.now()
    apply(waiting.splice(0))
  }
  setTimeout(show, Math.max(0, shownAt + PACE - performance.now()))
}

/** Keeps the live connection open while the program is on screen. */
export function useLive() {
  const [connected, setConnected] = useState(true)
  useEffect(() => {
    let socket: WebSocket | undefined
    let timer = 0
    let wait = 1000
    let ended = false
    const open = () => {
      socket = new WebSocket(`${location.origin.replace(/^http/, 'ws')}/api/v1/live`)
      let opened = false
      socket.onopen = () => {
        missed()
        // Anything may have changed while we were not listening. Before the first opening that is
        // only the moment since the lists were asked for.
        if (wait > 1000) askAgain(queryClient)
        else for (const key of [...FOLLOWED, 'update']) askAgain(queryClient, [key])
        opened = true
        wait = 1000
        setConnected(true)
      }
      socket.onmessage = (e) => hear(JSON.parse(e.data))
      socket.onclose = () => {
        if (ended) return
        setConnected(false)
        // A closed connection may also mean that the session is over.
        if (opened || wait > 4000) queryClient.invalidateQueries({ queryKey: ['state'] })
        wait = Math.min(wait * 1.7, 15_000)
        timer = window.setTimeout(open, wait)
      }
    }
    open()
    return () => {
      ended = true
      clearTimeout(timer)
      socket?.close()
    }
  }, [])
  return connected
}
