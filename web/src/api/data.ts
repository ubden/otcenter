import { useInfiniteQuery, useQuery } from '@tanstack/react-query'
import { useMemo } from 'react'
import { api } from './client'
import { useJobs } from './queries'
import type { DataFileDetail, DataFilePage, DataKind, DeviceData, Job, TextView } from './types'

/** Recipes and logs of a panel: how they come, and how many there are. */
export const useDeviceData = (device: string | undefined) =>
  useQuery({
    queryKey: ['data', device],
    queryFn: () => api<DeviceData>('GET', `/devices/${device}/data`),
    enabled: !!device,
  })

/** Recipes are looked through by name, so they come together as far as the server allows. */
const PAGE = { recipe: 200, log: 50 } as const satisfies Record<DataKind, number>

/** The files of one kind, page by page. */
export function useDataFiles(device: string, kind: DataKind) {
  const q = useInfiniteQuery({
    queryKey: ['data-files', device, kind],
    queryFn: ({ pageParam }) =>
      api<DataFilePage>('GET', `/devices/${device}/data/files?kind=${kind}&offset=${pageParam}&limit=${PAGE[kind]}`),
    initialPageParam: 0,
    getNextPageParam: (last, all) => {
      const read = all.reduce((n, p) => n + p.files.length, 0)
      return last.files.length && read < last.total ? read : undefined
    },
  })
  const files = useMemo(() => {
    // A file that came in between two pages would stand there twice.
    const all = q.data?.pages.flatMap((p) => p.files)
    return all && [...new Map(all.map((f) => [f.id, f])).values()]
  }, [q.data])
  return {
    files,
    total: q.data?.pages.at(-1)?.total ?? 0,
    error: q.error,
    loading: q.isFetchingNextPage,
    more: q.hasNextPage,
    next: q.fetchNextPage,
  }
}

export const useDataFile = (id: string) =>
  useQuery({ queryKey: ['data-file', id], queryFn: () => api<DataFileDetail>('GET', `/data-files/${id}`) })

/** What a file held at one time never changes, so neither does the difference of two. */
export const useDataText = (
  content: number | undefined,
  older: number | undefined,
  { on = true, near = false }: { on?: boolean; near?: boolean } = {},
) =>
  useQuery({
    queryKey: ['data-text', content, older, near],
    queryFn: () =>
      api<TextView>(
        'GET',
        `/data-contents/${content}/text?full=${!near}${older === undefined ? '' : `&older=${older}`}`,
      ),
    enabled: on && content !== undefined,
    staleTime: Number.POSITIVE_INFINITY,
    gcTime: 60_000,
  })

const isRound = (device: string) => (j: Job) => j.kind === 'data' && j.device_id === device
/** The round that fetches the files of this panel now. */
export const useDataJob = (device: string) => useJobs().data?.find((j) => isRound(device)(j) && !j.finished_at)
/** The last round that has ended, while the server still remembers it. */
export const useLastRound = (device: string) =>
  useJobs()
    .data?.filter((j) => isRound(device)(j) && j.finished_at)
    .sort((a, b) => b.finished_at! - a.finished_at!)[0]
