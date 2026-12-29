import { useEffect, useState } from 'react'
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

function apply(m: Live) {
  switch (m.type) {
    case 'status':
      queryClient.setQueryData<DeviceStatus[]>(['status'], (old = []) => [
        ...old.filter((s) => s.device_id !== m.data.device_id),
        m.data,
      ])
      break
    case 'event':
      queryClient.invalidateQueries({ queryKey: ['events'] })
      for (const l of listeners) l(m.data)
      break
    case 'job':
      queryClient.setQueryData<Job[]>(['jobs'], (old = []) => [m.data, ...old.filter((j) => j.id !== m.data.id)])
      break
    case 'history':
      for (const key of [['versions', m.data], ['version'], ['backups'], ['watches']])
        queryClient.invalidateQueries({ queryKey: key })
      break
    case 'screen':
      queryClient.invalidateQueries({ queryKey: ['screen', m.data] })
      break
    case 'inventory':
      for (const key of ['areas', 'devices', 'placements', 'status', 'demo', 'backups', 'watches', 'bridges'])
        queryClient.invalidateQueries({ queryKey: [key] })
      break
    case 'resync':
      queryClient.invalidateQueries()
      break
  }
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
      socket.onmessage = (e) => apply(JSON.parse(e.data))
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
