import { useQuery, useQueryClient } from '@tanstack/react-query'
import { useEffect, useMemo, useRef } from 'react'
import { ApiError, api, apiLines } from './client'
import { secondOf } from './copied'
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
  const take = (line: CopyTrial) => {
    last = line
    tell(line)
  }
  await apiLines('/copies/test', input, take, signal)
  // An answer that ends early says nothing about the place.
  if (last?.step !== 'done' && last?.step !== 'failed') throw new ApiError(0, 'server_unreachable', '')
}
