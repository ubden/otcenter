import { useMutation, useQuery } from '@tanstack/react-query'
import { api } from './client'
import { queryClient, useJobs } from './queries'
import type { CardList, DeviceCardImages, Job } from './types'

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

/** Begins work with a card and follows it. */
export function useCardOrder<In>(order: (input: In) => Promise<Job>) {
  const start = useMutation({
    mutationFn: order,
    onSuccess: (job) =>
      // A live message may have been faster and knows more.
      queryClient.setQueryData<Job[]>(['jobs'], (old = []) => (old.some((j) => j.id === job.id) ? old : [job, ...old])),
  })
  const job = useJobs().data?.find((j) => j.id === start.data?.id) ?? start.data
  return { start, job }
}
