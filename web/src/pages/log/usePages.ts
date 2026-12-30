import { useInfiniteQuery } from '@tanstack/react-query'
import { useMemo } from 'react'
import { api } from '../../api/client'

/**
 * A record on the server, newest first, that is read further back on request. `rows` takes the
 * lines out of an answer; it has to stay the same function.
 */
export function usePages<P, T extends { id: number }>(
  path: string,
  key: string[],
  size: number,
  rows: (page: P) => T[],
) {
  const q = useInfiniteQuery({
    queryKey: [...key, 'pages'],
    queryFn: ({ pageParam }) =>
      api<P>('GET', `${path}${path.includes('?') ? '&' : '?'}limit=${size}${pageParam ? `&before=${pageParam}` : ''}`),
    initialPageParam: 0,
    getNextPageParam: (last) => (rows(last).length < size ? undefined : rows(last).at(-1)?.id),
    staleTime: 0,
  })
  const pages = q.data?.pages
  const list = useMemo(() => pages?.flatMap(rows), [pages, rows])
  return { pages, list, error: q.error, more: q.hasNextPage, loading: q.isFetchingNextPage, older: q.fetchNextPage }
}
