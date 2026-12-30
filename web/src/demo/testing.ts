import type { Live } from '../api/types'
import type { Lang } from '../prefs'
import { loadLibrary } from '../site/library'
import { rest } from './recorded'
import { Refusal } from './refusal'
import { asServed } from './served'
import { Server } from './server'

/** A demo server for tests, with everything it has told. */
export async function demo(lang: Lang = 'tr') {
  const speaks = { lang }
  const server = await Server.start({
    lang: () => speaks.lang,
    needsLibrary: () => false,
    library: async () => {
      const { drivers } = await rest()
      return asServed(
        await loadLibrary(),
        drivers.map((d) => d.id),
      )
    },
  })
  const told: Live[] = []
  server.world.listen((m) => told.push(m))
  const ask = <T>(method: string, path: string, body?: unknown) => {
    const url = new URL(path, 'http://demo')
    return server.answer(method, url.pathname, url.searchParams, body) as Promise<T>
  }
  const refused = async (method: string, path: string, body?: unknown) => {
    try {
      await ask(method, path, body)
    } catch (e) {
      if (e instanceof Refusal) return `${e.status} ${e.code}`
      throw e
    }
    return 'answered'
  }
  return { server, told, ask, refused, speaks }
}
