import type {
  AutomaticInput,
  DataKind,
  DemoAction,
  Device,
  DeviceInput,
  LibraryData,
  Placement,
  PlanSize,
  User,
  Version,
  WriteBackInput,
} from '../api/types'
import type { DevicePassword } from '../api/types/DevicePassword'
import type { LoadLook } from '../api/types/LoadLook'
import type { SettleInput } from '../api/types/SettleInput'
import type { VersionInput } from '../api/types/VersionInput'
import type { Lang } from '../prefs'
import { bridgeDriver, equip } from './engineering'
import { NETWORK, search } from './finder'
import { liveIo } from './io'
import { Archive, compared } from './jobs'
import { heard, said } from './names'
import { Plan } from './plan'
import { Plant } from './plant'
import { Panels } from './recipes'
import { base, fewDevices, rest } from './recorded'
import { demoOnly, invalid, missing, Refusal } from './refusal'
import { type Ask, router, type Table } from './router'
import { samples } from './samples'
import { Screens } from './screens'
import type { Host } from './socket'
import { textOf } from './texts'
import { newId, World } from './world'
import { WriteBacks } from './writeback'

export interface Options {
  lang: () => Lang
  /** The whole library: large, so only on demand. */
  library: () => Promise<LibraryData>
  /** Whether the visitor is about to look at all of it. */
  needsLibrary: () => boolean
}

/** What may be asked without being signed in. */
const OPEN = ['GET /state', 'POST /auth/login', 'POST /auth/logout', 'GET /plans']

/** The server of OTCenter as far as a visitor can see it, made of a recording and living in the page. */
export class Server {
  readonly plant: Plant
  private readonly plan: Plan
  private readonly archive: Archive
  private readonly writeBacks: WriteBacks
  private readonly panels: Panels
  private readonly screens: Screens
  private readonly find: ReturnType<typeof router>
  private whole: LibraryData | undefined
  /** When the visitor signed in, or was let in with the page. */
  private cameAt = Date.now()

  private constructor(
    readonly world: World,
    private readonly options: Options,
  ) {
    this.plant = new Plant(world)
    this.plan = new Plan(world, this.plant)
    this.archive = new Archive(world, this.plant)
    this.writeBacks = new WriteBacks(world, this.plant, this.archive)
    this.panels = new Panels(world, this.plant)
    this.screens = new Screens(world, options.lang)
    this.plant.onEdit = (d, unit) => void this.archive.edit(d, unit)
    this.plant.onRecipe = (d) => this.panels.edit(d)
    this.plant.onScreen = (_, isOn) => this.screens.switch(isOn)
    this.find = router(this.table())
  }

  static async start(options: Options) {
    return new Server(new World(equip(await base())), options)
  }

  /** Answers a request with what goes back as JSON. Nothing means that there is nothing to say. */
  async answer(method: string, path: string, query: URLSearchParams, body?: unknown): Promise<unknown> {
    const lang = this.options.lang()
    const asked = `${method} ${path}`
    if (!this.world.user && !OPEN.some((o) => asked.startsWith(o))) throw new Refusal(401, 'login_required')
    const { answer, at } = this.find(method, path)
    const isFile = body instanceof Blob
    const value = await answer({ at, query, body: (isFile ? body : heard(body, lang)) as never })
    // The answer must not change any more while the page holds it.
    const isReady = value === undefined || value instanceof Blob || value instanceof ReadableStream
    return isReady ? value : said(structuredClone(value), lang)
  }

  /** Who answers at the address of a WebSocket. */
  socket(path: string, query: URLSearchParams): Host {
    const [, kind, id, ...more] = path.split('/')
    if (path === '/live') return this.live
    if (kind === 'devices' && id && more.join('/') === 'screen/live') return this.screens.live(id)
    if (kind === 'screens' && id && more[0] === 'replay')
      return this.screens.replay(id, Number(query.get('speed')) || 1)
    return ({ end }) => {
      end(1000)
      return {}
    }
  }

  private live: Host = ({ tell }) => ({
    left: this.world.listen((m) => tell(JSON.stringify(said(m, this.options.lang())))),
  })

  /** Everything looks different from one moment to the next, for instance the names in another language. */
  again() {
    this.world.publish({ type: 'resync' })
  }

  /** Only the devices of the plant are known until somebody needs the others. */
  private async allDevices() {
    this.whole ??= await this.options.library()
    return this.whole
  }

  /** Fetches the rest of the library and tells the page that there is more. */
  async fill() {
    if (this.whole) return
    await this.allDevices()
    this.again()
  }

  private async model(id: string) {
    const has = ({ vendors }: LibraryData) =>
      vendors.flatMap((v) => v.families.flatMap((f) => f.models)).find((m) => m.id === id)
    return has(this.whole ?? (await fewDevices())) ?? has(await this.allDevices())
  }

  private async validated(input: DeviceInput) {
    if (!(await this.model(input.model_id))) throw invalid('model')
    return input
  }

  private get me(): User {
    return this.world.user!
  }

  private table(): Table {
    return { ...this.reading(), ...this.changing() }
  }

  private reading(): Table {
    const { world, plant, panels, archive, screens, writeBacks } = this
    const recorded = (path: string) => async () => (await rest())[path]
    const of =
      <T>(pick: (d: Awaited<ReturnType<typeof rest>>['of'][string]) => T, other: T) =>
      async ({ at: [id] }: Ask) => {
        world.device(id!)
        const known = (await rest()).of[id!]
        return known ? pick(known) : other
      }
    return {
      'GET /state': () => ({ ...world.base.state, user: world.user }),
      'GET /areas': () => world.areas,
      'GET /devices': () => {
        const name = (d: Device) => said(d.name, this.options.lang())
        return world.devices.toSorted((a, b) => (name(a) < name(b) ? -1 : 1))
      },
      'GET /devices/:': ({ at }) => world.device(at[0]!),
      'GET /placements': () => world.placements,
      'GET /status': () => [...world.status.values()],
      'GET /ways': () => world.ways,
      'GET /drivers': async () => [...(await rest()).drivers, bridgeDriver],
      'GET /backups': () => archive.states(),
      'GET /backups/policy': () => world.base['backups/policy'],
      'GET /jobs': () => world.jobs.slice(0, 100),
      'GET /demo': () => world.base.demo,
      'GET /discovery/networks': () => [{ range: NETWORK, address: null }],
      'GET /bridges': () => world.base.bridges,
      'GET /watches': () => world.base.watches,
      'GET /copies': () => world.base.copies,
      'GET /update': () => world.base.update,
      'GET /screens/policy': () => world.base['screens/policy'],
      'GET /events': ({ query }) => this.events(query),
      'GET /library': () => this.whole ?? (this.options.needsLibrary() ? this.allDevices() : fewDevices()),
      ...Object.fromEntries(
        ['formats', 'network', 'about', 'load/trust', 'cards', 'restore'].map((path) => [
          `GET /${path}`,
          recorded(path),
        ]),
      ),
      'GET /cards/:': async ({ at }) => (await rest()).looks[at[0]!] ?? Promise.reject(missing('card')),
      'GET /users': async () => {
        const { users } = await rest()
        const me = world.user && { ...world.user, last_login: this.cameAt }
        const isNew = me && !users.some((u) => u.id === me.id)
        return isNew ? [...users, me] : users.map((u) => (u.id === me?.id ? me : u))
      },
      'GET /audit': async ({ query }) => this.audit(query),
      'GET /audit/verify': recorded('audit/verify'),
      'GET /devices/:/samples': ({ at, query }) => samples(world, at[0]!, Number(query.get('hours')) || 24),
      'GET /devices/:/io': ({ at }) => liveIo(world, plant, at[0]!, () => this.model(world.device(at[0]!).model_id)),
      'GET /devices/:/versions': ({ at }) => archive.versions(at[0]!),
      'GET /versions/:': async ({ at }) => {
        const { book, version, content } = await archive.find(at[0]!)
        const { files, texts } = book.details[content]!
        return { version, files, texts: texts.map(({ part: _, ...t }) => t) }
      },
      'GET /versions/:/compare/:': async ({ at }) => {
        const [now, before] = [await archive.find(at[0]!), await archive.find(at[1]!)]
        return now.content === before.content ? [] : compared(now.book, now.content, before.content)
      },
      'GET /versions/:/restore': ({ at }) => writeBacks.look(at[0]!),
      'GET /versions/:/text': async ({ at, query }) => {
        const { book, content } = await archive.find(at[0]!)
        const older = query.get('older')
        return textOf(book, content, older ? (await archive.find(older)).content : undefined, {
          file: query.get('file') ?? '',
          path: query.get('path') ?? '',
          full: query.get('full') === 'true',
        })
      },
      'GET /devices/:/screen': ({ at }) => screens.look(at[0]!),
      'GET /devices/:/copies': of((d) => d.copies, []),
      'GET /devices/:/running': of((d) => d.running, null),
      'GET /devices/:/card-images': of((d) => d.images, { images: [], usual: null }),
      'GET /devices/:/data': ({ at }) => panels.data(at[0]!),
      'GET /devices/:/data/files': ({ at, query }) => {
        const [offset, limit] = [Number(query.get('offset')), Number(query.get('limit')) || 50]
        return panels.files(at[0]!, (query.get('kind') ?? 'recipe') as DataKind, offset, limit)
      },
      'GET /data-files/:': ({ at }) => panels.file(at[0]!),
      'GET /data-contents/:/text': ({ at, query }) => {
        const older = query.get('older')
        return panels.text(Number(at[0]), older === null ? undefined : Number(older), query.get('full') !== 'false')
      },
      'GET /about/licences/:': async ({ at }) => {
        if (at[0] !== 'agpl') throw missing('licence')
        const { default: text } = await import('../../../LICENSE?raw')
        return new Blob([text], { type: 'text/plain' })
      },
      // Asked by the page itself, before anybody wants to load: a reason, not a refusal.
      'GET /devices/:/load': async (ask): Promise<LoadLook> => ({
        program: null,
        board: null,
        can_return: false,
        running: await of((d) => d.running, null)(ask),
        doubts: [{ code: demoOnly().code, detail: '' }],
      }),
      // Needs a board, or a file that only a server holds.
      ...Object.fromEntries(
        [
          ...['/devices/:/load/settings', '/load/library', '/versions/:/file', '/versions/:/zip'],
          ...['/data-contents/:/file', '/card-images/:/file'],
        ].map((path) => [`GET ${path}`, () => Promise.reject(demoOnly())]),
      ),
      'GET /plans/:': ({ at }) => world.plans.get(at[0]!) ?? Promise.reject(missing('plan')),
    }
  }

  private changing(): Table {
    const { world, plant, plan, panels, archive, screens, writeBacks } = this
    return {
      'POST /auth/login': ({ body }) => this.login(body),
      'POST /auth/logout': () => {
        world.user = null
      },
      'POST /areas': ({ body }) => plan.createArea(body),
      'PATCH /areas/:': ({ at, body }) => plan.renameArea(at[0]!, (body as { name: string }).name),
      'DELETE /areas/:': ({ at }) => plan.removeArea(at[0]!),
      'PUT /areas/:/plan': ({ at, query, body }) => {
        const size = { width: Number(query.get('width')), height: Number(query.get('height')) }
        return plan.setPlan(at[0]!, size, body)
      },
      'PATCH /areas/:/plan': ({ at, body }) => plan.resizePlan(at[0]!, body as PlanSize),
      'DELETE /areas/:/plan': ({ at }) => plan.removePlan(at[0]!),
      'POST /placements': ({ body }) => plan.place(body as Placement[]),
      'POST /devices': async ({ body }) => plan.createDevice(await this.validated(body)),
      'PUT /devices/:': async ({ at, body }) => plan.updateDevice(at[0]!, await this.validated(body)),
      'DELETE /devices/:': ({ at }) => plan.removeDevice(at[0]!),
      // Only that there is one. The password itself is forgotten at once.
      'PUT /devices/:/password': ({ at, body }) => {
        const [d, { password, program }] = [world.device(at[0]!), body as DevicePassword]
        const way = program ? d.program : d
        if (way) way.has_password = !!password
        world.publish({ type: 'inventory' })
        return d
      },
      'POST /devices/test': ({ body }) => {
        const { device_id, driver, host } = body as { device_id: string | null; driver: string; host: string }
        if (!host.trim()) throw invalid('host')
        const known = world.devices.find((d) => d.id === device_id && d.driver === driver)
        return pause(500).then(() => plant.test(known ?? ({ id: '', driver, host } as Device)))
      },
      'POST /discovery': ({ body }) => search(world, plant, body, this.options.lang),
      'POST /devices/:/check': ({ at }) => pause(180).then(() => plant.check(at[0]!)),
      'POST /devices/:/backup': ({ at, body }) => {
        const { note } = (body ?? {}) as { note?: string }
        const job = archive.start(at[0]!, this.me.username, note ?? '')
        world.note('backup.start', world.device(at[0]!).name)
        return job
      },
      'PUT /devices/:/automatic': ({ at, body }) => {
        const { automatic } = body as AutomaticInput
        Object.assign(world.backups.get(at[0]!) ?? {}, { automatic })
        world.note('backup.automatic', world.device(at[0]!).name, { on: automatic })
        world.publish({ type: 'history', data: at[0]! })
      },
      'POST /devices/:/settle': ({ at, body }) => {
        const state = world.backups.get(at[0]!)
        const number = Math.max(state?.device_version ?? 0, state?.project_version ?? 0)
        if (!state || !number) throw new Refusal(409, 'no_version')
        if (state.changed_at === (body as SettleInput).changed_at) state.changed_at = null
        world.note('program.settle', world.device(at[0]!).name, { version: number })
        world.publish({ type: 'history', data: at[0]! })
      },
      'POST /versions/:/restore': ({ at, body }) => writeBacks.start(at[0]!, body as WriteBackInput, this.me.username),
      'PATCH /versions/:': async ({ at, body }) => this.mark((await archive.find(at[0]!)).version, body),
      'POST /events/ack': ({ body }) => this.acknowledge(body),
      'POST /demo/:': ({ at, body }) => {
        plant.touched.add(at[0]!)
        return plant.act(at[0]!, body as DemoAction)
      },
      'POST /devices/:/data/fetch': ({ at }) => panels.fetch(at[0]!, this.me.username),
      'POST /devices/:/screen/check': ({ at }) => screens.check(at[0]!),
      'DELETE /devices/:/screen/seats/:': ({ at }) => screens.stop(at[1]!),
    }
  }

  private async login({ username }: { username: string }): Promise<User> {
    const name = username.trim()
    const { users } = await rest()
    const known = users.find((u) => u.username === name.toLowerCase()) as User | undefined
    const made: User = {
      id: newId(),
      username: name || 'demo',
      name: name || 'Demo',
      role: 'admin',
      disabled: false,
      created_at: Date.now(),
    }
    this.world.user = known ?? made
    this.cameAt = Date.now()
    this.world.note('login', '')
    return this.world.user
  }

  private mark(v: Version, { note, approved }: VersionInput): Version {
    if (note !== null && note !== undefined) v.note = note
    if (approved !== null && approved !== undefined)
      Object.assign(v, { approved_by: approved ? this.me.username : null, approved_at: approved ? Date.now() : null })
    const detail = { version: v.number, note: note ?? null, approved: approved ?? null }
    this.world.note('version.update', this.world.device(v.device_id).name, detail)
    this.world.publish({ type: 'history', data: v.device_id })
    return v
  }

  private events(query: URLSearchParams) {
    const [device, before] = [query.get('device'), Number(query.get('before')) || undefined]
    const limit = Math.min(Number(query.get('limit')) || 100, 500)
    const all = this.world.events.filter((e) => !device || e.device_id === device)
    const events = all.filter((e) => !before || e.id < before).slice(0, limit)
    const last = events.at(-1)?.id ?? 0
    const isWaiting = (e: (typeof all)[number]) => e.id < last && !e.acknowledged_at && e.severity !== 'info'
    return { events, waiting: before ? [] : all.filter(isWaiting), cut: false }
  }

  private acknowledge(ids: number[]) {
    const open = this.world.events.filter((e) => ids.includes(e.id) && !e.acknowledged_at)
    for (const e of open) Object.assign(e, { acknowledged_by: this.me.username, acknowledged_at: Date.now() })
    if (open.length) this.world.publish({ type: 'seen' })
  }

  private async audit(query: URLSearchParams) {
    const { audit } = await rest()
    const last = audit[0]?.id ?? 0
    const all = [...this.world.audit.map((e) => ({ ...e, id: last + e.id })), ...audit]
    const before = Number(query.get('before')) || Number.POSITIVE_INFINITY
    return all.filter((e) => e.id < before).slice(0, Number(query.get('limit')) || 100)
  }
}

const pause = (ms: number) => new Promise((done) => setTimeout(done, ms))
