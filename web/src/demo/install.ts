import floor from '../../../crates/otc-server/assets/demo-plan.svg'
import { plans } from '../api/plans'
import type { Lang } from '../prefs'
import { loadLibrary } from '../site/library'
import { heardLater } from './later'
import { rest } from './recorded'
import { Refusal } from './refusal'
import { asServed } from './served'
import { Server } from './server'
import { PageSocket } from './socket'
import { live } from './story'

const API = '/api/v1'

export interface Page {
  lang: () => Lang
  /** Whether the visitor is about to look at the whole library. */
  needsLibrary: () => boolean
}

/** Puts the server of this page before `fetch` and `WebSocket`. Every other address goes where it always went. */
export function install(page: Page) {
  let running: Server | undefined
  let starting: Promise<Server> | undefined
  const server = () => {
    starting ??= Server.start({
      ...page,
      library: async () => {
        const [vendors, { drivers }] = await Promise.all([loadLibrary(), rest()])
        return asServed(
          vendors,
          drivers.map((d) => d.id),
        )
      },
    }).then((s) => {
      running = s
      live(s)
      return s
    })
    // What the page needs did not come. The next request tries again.
    starting.catch(() => {
      starting = undefined
    })
    return starting
  }

  const real = window.fetch.bind(window)
  window.fetch = async (input, init) => {
    const url = new URL(input instanceof Request ? input.url : input, location.href)
    if (url.origin !== location.origin || !url.pathname.startsWith(`${API}/`)) return real(input, init)
    return answered(await server(), init?.method ?? 'GET', url, init)
  }

  window.WebSocket = new Proxy(window.WebSocket, {
    construct(Real, args: [string | URL, string?]) {
      const url = new URL(args[0], location.origin.replace(/^http/, 'ws'))
      if (url.host !== location.host || !url.pathname.startsWith(`${API}/`)) return Reflect.construct(Real, args)
      const path = url.pathname.slice(API.length)
      return new PageSocket(url.href, heardLater(server().then((s) => s.socket(path, url.searchParams))))
    },
  })

  const shown = new Map<Blob, string>()
  plans.url = (hash) => {
    const image = running?.world.plans.get(hash)
    // The plant begins with one plan. Every other one was uploaded in this page.
    if (!image) return floor
    if (!shown.has(image)) shown.set(image, URL.createObjectURL(image))
    return shown.get(image)!
  }
  return server
}

/** Runs a request through the server of the page, with the time that a network would take. */
async function answered(server: Server, method: string, url: URL, init?: RequestInit): Promise<Response> {
  const { signal, body } = init ?? {}
  await new Promise((done) => setTimeout(done, 15 + Math.random() * 45))
  signal?.throwIfAborted()
  const said = (status: number, value: unknown) => Response.json(value, { status })
  try {
    const given = typeof body === 'string' ? JSON.parse(body) : (body ?? undefined)
    const value = await server.answer(method, url.pathname.slice(API.length), url.searchParams, given)
    signal?.throwIfAborted()
    if (value === undefined) return new Response(null, { status: 204 })
    if (value instanceof ReadableStream)
      return new Response(value.pipeThrough(new TextEncoderStream(), { signal: signal ?? undefined }))
    return value instanceof Blob ? new Response(value) : said(200, value)
  } catch (e) {
    signal?.throwIfAborted()
    if (e instanceof Refusal) return said(e.status, { code: e.code, detail: e.detail })
    // A file of the page did not come. That is what a server that cannot be reached looks like.
    if (e instanceof TypeError && /import|fetch|module/i.test(e.message)) throw e
    console.error(e)
    return said(500, { code: 'internal', detail: '' })
  }
}
