import { useQuery } from '@tanstack/react-query'
import { useCallback, useEffect, useRef, useState } from 'react'
import { ApiError, api, apiLines } from '../../../api/client'
import type { DiscoveryInput, DiscoveryNetwork, DiscoveryStep } from '../../../api/types'
import type { Found } from './found'

export interface Finding {
  state: 'idle' | 'running' | 'done' | 'stopped'
  found: Found[]
  done: number
  total: number
  error: unknown
}
const NOTHING: Finding = { state: 'idle', found: [], done: 0, total: 0, error: null }

/** Networks that this server could search, as a suggestion. */
export const useNetworks = () =>
  useQuery({
    queryKey: ['discovery', 'networks'],
    queryFn: () => api<DiscoveryNetwork[]>('GET', '/discovery/networks'),
    staleTime: 60_000,
  })

/** One search at a time. It ends with the page that shows it. */
export function useFinder() {
  const [now, setNow] = useState(NOTHING)
  const running = useRef<AbortController>(undefined)
  useEffect(() => () => running.current?.abort(), [])

  const start = useCallback(async (input: DiscoveryInput) => {
    running.current?.abort()
    const own = new AbortController()
    running.current = own
    setNow({ ...NOTHING, state: 'running' })
    const tell = (c: Partial<Finding> | ((f: Finding) => Finding)) => {
      if (running.current === own) setNow((f) => (typeof c === 'function' ? c(f) : { ...f, ...c }))
    }
    let ended = false
    try {
      await apiLines<DiscoveryStep>(
        '/discovery',
        input,
        (step) => {
          if (step.kind === 'finished') ended = true
          else if (step.kind === 'progress') tell({ done: step.done, total: step.total })
          else {
            const { kind: _, ...device } = step
            tell((f) => ({ ...f, found: [...f.found.filter((d) => d.address !== device.address), device] }))
          }
        },
        own.signal,
      )
      if (!ended) throw new ApiError(0, 'server_unreachable', '')
      tell({ state: 'done' })
    } catch (error) {
      if (!own.signal.aborted) tell({ state: 'done', error })
    }
  }, [])

  const stop = useCallback(() => {
    running.current?.abort()
    setNow((f) => (f.state === 'running' ? { ...f, state: 'stopped' } : f))
  }, [])
  return { ...now, start, stop }
}
