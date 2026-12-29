import { useQuery } from '@tanstack/react-query'
import { EVERY, extend, type Watched } from '../pages/device/pins/trace'
import { ApiError, api } from './client'
import type { LiveIo } from './types'

export const needsAddresses = (error: unknown) => error instanceof ApiError && error.code === 'io_unknown'

/** Inputs and outputs of a device, read again and again while the page is open. */
export const useLiveIo = (device: string, version: number, on: boolean) =>
  useQuery({
    queryKey: ['io', device, version],
    queryFn: async ({ client, queryKey }): Promise<Watched> => {
      const before = client.getQueryData<Watched>(queryKey)
      try {
        return extend(before, await api<LiveIo>('GET', `/devices/${device}/io`))
      } catch (error) {
        if (error instanceof ApiError && error.status === 401) throw error
        // A failed look is an answer as well: what is on the page stays there.
        return { past: [], ...before, error }
      }
    },
    enabled: on,
    refetchInterval: ({ state }) => {
      const error = state.data?.error
      // The server leaves a device that failed alone for ten seconds.
      return needsAddresses(error) ? false : error ? 10_000 : EVERY
    },
    structuralSharing: false,
  })
