import { demoOnly, missing } from './refusal'

export interface Ask {
  /** What stood at the places with a colon, in that order. */
  at: string[]
  query: URLSearchParams
  /** Read from JSON, or a file. */
  body: never
}
type Answer = (ask: Ask) => unknown
export type Table = Record<string, Answer>

/** Finds who answers a request. The key is `GET /devices/:/io`. */
export function router(table: Table) {
  const routes = Object.entries(table).map(([key, answer]) => {
    const [method, path] = key.split(' ') as [string, string]
    return { method, parts: path.split('/'), answer }
  })
  return (method: string, path: string): { answer: Answer; at: string[] } => {
    const parts = path.split('/').map(decodeURIComponent)
    for (const r of routes) {
      if (r.method !== method || r.parts.length !== parts.length) continue
      if (!r.parts.every((p, i) => p === ':' || p === parts[i])) continue
      return { answer: r.answer, at: parts.filter((_, i) => r.parts[i] === ':') }
    }
    // Every order that is not in the table is one that the demo cannot carry out.
    throw method === 'GET' ? missing('address') : demoOnly()
  }
}
