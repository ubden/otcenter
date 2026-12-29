import { useQuery } from '@tanstack/react-query'
import { api } from './client'
import type { CardList, DeviceCardImages } from './types'

export const useCardImages = (device: string, on = true) =>
  useQuery({
    enabled: on,
    queryKey: ['card-images', device],
    queryFn: () => api<DeviceCardImages>('GET', `/devices/${device}/card-images`),
  })

/** The disks of the computer with the server, asked for again and again while somebody chooses. */
export const useCards = (on: boolean) =>
  useQuery({
    queryKey: ['cards'],
    queryFn: () => api<CardList>('GET', '/cards'),
    enabled: on,
    refetchInterval: 3000,
    staleTime: 0,
    // Cards come and go: an old list would offer one that is no longer there.
    gcTime: 0,
  })
