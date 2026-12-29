import { useEffect, useState } from 'react'
import { gather, merge } from './gather'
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

function apply(messages: Live[]) {
  const { statuses, jobs, events, stale, resync } = gather(messages)
  if (statuses.size)
    queryClient.setQueryData<DeviceStatus[]>(['status'], (old = []) => merge(old, statuses, (s) => s.device_id))
  if (jobs.size) queryClient.setQueryData<Job[]>(['jobs'], (old = []) => merge(old, jobs, (j) => j.id, true))
  if (resync) queryClient.invalidateQueries()
  else for (const queryKey of stale) queryClient.invalidateQueries({ queryKey })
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
        // Anything may have changed while we were not listening.
        if (wait > 1000) queryClient.invalidateQueries()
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
