import type { Query, QueryClient, QueryKey } from '@tanstack/react-query'

const twice = new WeakSet<Query>()

/**
 * Asks again for what may be outdated. A first answer that is still on its way may be older than
 * the reason to ask, and the client would take it for the new one. So it is asked for once more.
 */
export function askAgain(client: QueryClient, queryKey?: QueryKey) {
  for (const q of client.getQueryCache().findAll({ queryKey, fetchStatus: 'fetching' })) {
    if (q.state.data !== undefined || twice.has(q)) continue
    twice.add(q)
    const stop = client.getQueryCache().subscribe(({ query, type }) => {
      const gone = type === 'removed'
      if (query !== q || (!gone && q.state.fetchStatus === 'fetching')) return
      stop()
      twice.delete(q)
      if (!gone && q.state.data !== undefined) client.invalidateQueries({ queryKey: q.queryKey, exact: true })
    })
  }
  return client.invalidateQueries({ queryKey })
}
