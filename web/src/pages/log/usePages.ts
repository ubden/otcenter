import {
  type InfiniteData,
  infiniteQueryOptions,
  type QueryClient,
  type QueryKey,
  useInfiniteQuery,
  useQueryClient,
} from '@tanstack/react-query'
import { useMemo } from 'react'
import { askAgain } from '../../api/again'
import { api } from '../../api/client'
import { useStable } from '../factory/useStable'

/** Where an older page begins, and the newest page as it was read last. */
export interface From<P> {
  before: number
  newest: P
}
type Ask<P> = (limit: number, before?: number) => Promise<P>
type Reread<P> = (ask: Ask<P>, size: number, from: From<P> | undefined, known: P[] | undefined) => Promise<P>

export const pagesOf = <P, T extends { id: number }>(
  ask: Ask<P>,
  key: string[],
  size: number,
  rows: (page: P) => T[],
  reread?: Reread<P>,
) =>
  infiniteQueryOptions({
    queryKey: [...key, 'pages'],
    queryFn: ({ pageParam: from, client, queryKey }) =>
      reread ? reread(ask, size, from, client.getQueryData<InfiniteData<P>>(queryKey)?.pages) : ask(size, from?.before),
    initialPageParam: undefined as From<P> | undefined,
    getNextPageParam: (last, all) => {
      const before = rows(last).length < size ? undefined : rows(last).at(-1)?.id
      return before ? { before, newest: all[0]! } : undefined
    },
    staleTime: 0,
    // Each line of a page that moved on by one would be compared with its neighbour, and copied.
    structuralSharing: !reread,
  })

/**
 * Asks for the next older page. The client breaks off for it what is on its way, such as the answer about
 * a new event, and would not ask for that again before the next one. So it is asked for once more.
 */
export async function furtherBack(client: QueryClient, queryKey: QueryKey, next: () => Promise<unknown>) {
  const isCut = client.getQueryState(queryKey)?.fetchStatus === 'fetching'
  await next()
  if (isCut) await askAgain(client, queryKey)
}

/**
 * A record on the server, newest first, that is read further back on request. `rows` takes the
 * lines out of an answer; it has to stay the same function. `reread` may answer from the pages
 * that are here already; without it every page is asked for again.
 */
export function usePages<P, T extends { id: number }>(
  path: string,
  key: string[],
  size: number,
  rows: (page: P) => T[],
  reread?: Reread<P>,
) {
  const ask: Ask<P> = (limit, before) =>
    api<P>('GET', `${path}${path.includes('?') ? '&' : '?'}limit=${limit}${before ? `&before=${before}` : ''}`)
  const client = useQueryClient()
  const options = pagesOf(ask, key, size, rows, reread)
  const q = useInfiniteQuery(options)
  const older = useStable(() => furtherBack(client, options.queryKey, q.fetchNextPage))
  const pages = q.data?.pages
  const list = useMemo(() => pages?.flatMap(rows), [pages, rows])
  return { pages, list, error: q.error, more: q.hasNextPage, loading: q.isFetchingNextPage, older }
}
