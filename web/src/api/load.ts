import { useQuery } from '@tanstack/react-query'
import { api } from './client'
import { isInTheFile } from './doubts'
import { useAppState, useDrivers, useJobs } from './queries'
import type { Device, Job, LoadLook, LoadTrust, RunningProgram } from './types'

/** Whether stored programs can be loaded into this device over the network. */
export function useTakesPrograms(device: Device | undefined) {
  const driver = useDrivers().data?.find((d) => d.id === device?.driver)
  return (
    !!device?.host && !!driver?.capabilities.some((c) => c.function === 'program_write' && c.access === 'automatic')
  )
}

/** The program that a board runs, as far as somebody has seen it. */
export const useRunning = (device: string, on: boolean) =>
  useQuery({
    queryKey: ['running', device],
    queryFn: () => api<RunningProgram | null>('GET', `/devices/${device}/running`),
    enabled: on,
  })

/**
 * What would be loaded and what speaks against it. With `watch` it looks again by itself while a
 * reason can go away: a board comes back and a setting is changed without a word to this page.
 */
export const useLook = (
  device: string,
  version: string | null | undefined,
  { on = true, watch }: { on?: boolean; watch?: boolean } = {},
) =>
  useQuery({
    queryKey: ['load', device, version],
    queryFn: () => api<LoadLook>('GET', `/devices/${device}/load?version=${version}`),
    enabled: on && !!version,
    staleTime: 0,
    refetchInterval: (q) =>
      watch && (q.state.error || q.state.data?.doubts.some((d) => !isInTheFile(d))) ? 5000 : false,
  })

/** What a board has to know before it takes programs from this server. */
export const useTrust = () =>
  useQuery({ queryKey: ['load-trust'], queryFn: () => api<LoadTrust>('GET', '/load/trust'), staleTime: 0 })

export const isLoadOf = (device: string) => (j: Job) => j.kind === 'load' && j.device_id === device

/** Only who began a load has said that the machine is safe, and only they may restart the board. */
export function useIsMine(load: Job | undefined) {
  const me = useAppState().data?.user?.username
  return !!load && load.actor === me
}

/** The load of a device that goes on now. */
export const useActiveLoad = (device: string) => useJobs().data?.find((j) => isLoadOf(device)(j) && !j.finished_at)
