import { useQuery } from '@tanstack/react-query'
import { api } from './client'
import { useDrivers, useJobs } from './queries'
import type { Device, Job, WriteBackLook } from './types'

/** OTCenter writes a version of this device back by itself, over the protocol that read it. */
export function useGoesBack(device: Device | undefined) {
  const way = device?.program?.driver ?? device?.driver
  const driver = useDrivers().data?.find((d) => d.id === way)
  return !!driver?.capabilities.some((c) => c.function === 'restore')
}

/** What would be written back and what speaks against it. A reason can go away by itself, so it looks again. */
export const useWriteBackLook = (version: string | undefined, on: boolean) =>
  useQuery({
    queryKey: ['write-back', version],
    queryFn: () => api<WriteBackLook>('GET', `/versions/${version}/restore`),
    enabled: on && !!version,
    staleTime: 0,
    refetchInterval: (q) => (q.state.error || (q.state.data?.way && q.state.data.doubts.length) ? 5000 : false),
  })

export const isWriteBackOf = (device: string) => (j: Job) => j.kind === 'restore' && j.device_id === device

/** The restore into a device that goes on now. */
export const useActiveWriteBack = (device: string) =>
  useJobs().data?.find((j) => isWriteBackOf(device)(j) && !j.finished_at)
