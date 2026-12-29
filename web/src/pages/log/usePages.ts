import { useInfiniteQuery } from '@tanstack/react-query'
import { useMemo } from 'react'
import { api } from '../../api/client'

/** A record on the server, newest first, that is read further back on request. */
export function usePages<T extends { id: number }>(path: string, key: string[], size: number, enabled = true) {
  const q = useInfiniteQuery({
    queryKey: [...key, 'pages'],
    queryFn: ({ pageParam }) =>
      api<T[]>(
        'GET',
        `${path}${path.includes('?') ? '&' : '?'}limit=${size}${pageParam ? `&before=${pageParam}` : ''}`,
      ),
    initialPageParam: 0,
    getNextPageParam: (last) => (last.length < size ? undefined : last.at(-1)?.id),
    enabled,
    staleTime: 0,
  })
  const list = useMemo(() => q.data?.pages.flat(), [q.data])
  return { list, error: q.error, more: q.hasNextPage, loading: q.isFetchingNextPage, older: q.fetchNextPage }
}
