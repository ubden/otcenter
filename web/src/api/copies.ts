import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useEffect, useMemo, useRef } from 'react'
import { ApiError, api } from './client'
import { lines, secondOf } from './copied'
import { useJobs } from './queries'
import type { Copied, CopyTarget, CopyTestInput, CopyTrial } from './types'

export const useCopies = () =>
  useQuery({ queryKey: ['copies'], queryFn: () => api<CopyTarget[]>('GET', '/copies'), refetchInterval: 60_000 })

/** Nothing without a second copy that is switched on: then there is nothing to say about a version. */
export function useCopied(device: string) {
  const client = useQueryClient()
  const targets = useCopies().data
  const on = !!targets?.some((t) => t.enabled)
  const { data } = useQuery({
    enabled: on,
    queryKey: ['copied', device],
    queryFn: () => api<Copied[]>('GET', `/devices/${device}/copies`),
  })
  const ended = useJobs().data?.filter((j) => j.kind === 'copy' && j.finished_at).length
  const before = useRef(ended)
  useEffect(() => {
    if (before.current !== undefined && before.current !== ended)
      client.invalidateQueries({ queryKey: ['copied', device] })
    before.current = ended
  }, [client, device, ended])
  return useMemo(() => (on && data ? secondOf(data, targets ?? []) : undefined), [on, data, targets])
}

/** Tries a target, and tells every result as soon as the server knows it. */
export async function tryTarget(input: CopyTestInput, tell: (t: CopyTrial) => void, signal: AbortSignal) {
  let last: CopyTrial | undefined
  const take = lines((line) => {
    last = JSON.parse(line) as CopyTrial
    tell(last)
  })
  let res: Response
  try {
    res = await fetch('/api/v1/copies/test', {
      method: 'POST',
      headers: { 'X-OTC': '1', 'Content-Type': 'application/json' },
      body: JSON.stringify(input),
      signal,
    })
  } catch (e) {
    throw new ApiError(0, 'server_unreachable', String(e))
  }
  if (!res.ok) {
    const error = await res.json().catch(() => ({}))
    throw new ApiError(res.status, error.code ?? 'internal', error.detail ?? '')
  }
  try {
    const reader = res.body!.pipeThrough(new TextDecoderStream()).getReader()
    for (let part = await reader.read(); !part.done; part = await reader.read()) take(part.value)
  } catch (e) {
    throw new ApiError(0, 'server_unreachable', String(e))
  }
  // An answer that ends early says nothing about the place.
  if (last?.step !== 'done' && last?.step !== 'failed') throw new ApiError(0, 'server_unreachable', '')
}
