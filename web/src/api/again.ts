import type { Query, QueryClient, QueryKey } from '@tanstack/react-query'

const twice = new WeakSet<Query>()
/** Somebody has asked for the next page and waits for it. */
const isFurther = (q: Query) => q.state.data !== undefined && !!q.state.fetchMeta?.fetchMore

/**
 * Asks again for what may be outdated. A first answer that is still on its way may be older than
 * the reason to ask, and the client would take it for the new one. So it is asked for once more.
 * A further page is not broken off either: where something happens all the time, it would never come.
 * The same is true of news about events. Faster than the server answers, they would show nothing until it is
 * quiet again, and what is broken off still holds one of the few connections of the browser.
 */
export function askAgain(client: QueryClient, queryKey?: QueryKey) {
  const awaited = new Set<Query>()
  const isNews = queryKey?.[0] === 'events'
  for (const q of client.getQueryCache().findAll({ queryKey, fetchStatus: 'fetching' })) {
    if (isFurther(q) || (isNews && q.state.data !== undefined)) awaited.add(q)
    else if (q.state.data !== undefined) continue
    if (twice.has(q)) continue
    twice.add(q)
    const stop = client.getQueryCache().subscribe(({ query, type }) => {
      const gone = type === 'removed'
      if (query !== q || (!gone && q.state.fetchStatus === 'fetching')) return
      stop()
      twice.delete(q)
      if (!gone && q.state.data !== undefined) client.invalidateQueries({ queryKey: q.queryKey, exact: true })
    })
  }
  return client.invalidateQueries({ queryKey, predicate: (q) => !awaited.has(q) })
}
