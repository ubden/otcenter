import type {
  DataFile,
  DataFileDetail,
  DataFilePage,
  DataKind,
  DataWork,
  Device,
  DeviceData,
  Job,
  TextView,
} from '../api/types'
import type { Plant } from './plant'
import { type Recipes, recipes, rest } from './recorded'
import { demoOnly, missing, Refusal } from './refusal'
import { newId, type World } from './world'

const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms))
const NOTICED = 2500

/** The recipes and logs of the syrup panel. No other device of the plant hands out files. */
export class Panels {
  private book: Promise<Recipes> | undefined
  /** Presses of the button that were not fetched yet, and all of them. */
  private waiting = 0
  private turn = 0
  /** Contents that came on this page, and the recorded ones they equal. */
  private readonly made = new Map<number, number>()

  constructor(
    private readonly world: World,
    private readonly plant: Plant,
  ) {}

  private open() {
    if (!this.book) {
      this.book = recipes().then((b) => structuredClone(b))
      // The next one who asks tries again.
      this.book.catch(() => {
        this.book = undefined
      })
    }
    return this.book
  }

  private async has(device: string) {
    return !!(await rest()).of[device]?.data.way
  }

  async data(device: string): Promise<DeviceData> {
    this.world.device(device)
    const recorded = (await rest()).of[device]?.data
    const empty = { recipes: 0, logs: 0, contents: 0, bytes: 0 }
    if (!recorded?.way) return recorded ?? { way: null, totals: empty, panel: null }
    const { files, details } = await this.open()
    const contents = Object.values(details).flat()
    const hour = 3_600_000
    const at = this.fetchedAt ?? Date.now() - ((Date.now() - this.world.since) % hour) - 12 * 60_000
    return {
      ...recorded,
      way: { ...recorded.way, tried_at: at, done_at: at, due_at: at + recorded.way.every_hours * hour },
      totals: {
        recipes: files.recipe.length,
        logs: files.log.length,
        contents: contents.length,
        bytes: contents.reduce((n, c) => n + c.size, 0),
      },
    }
  }
  private fetchedAt: number | undefined

  async files(device: string, kind: DataKind, offset: number, limit: number): Promise<DataFilePage> {
    if (!(await this.has(device))) return { files: [], total: 0 }
    const all = (await this.open()).files[kind]
    return { files: all.slice(offset, offset + limit), total: all.length }
  }

  async file(id: string): Promise<DataFileDetail> {
    const { files, details } = await this.open()
    const file = [...files.recipe, ...files.log].find((f) => f.id === id)
    if (!file) throw missing('data_file')
    return { file, contents: details[id] ?? [] }
  }

  async text(id: number, older: number | undefined, full: boolean): Promise<TextView> {
    const { texts, pairs } = await this.open()
    const [now, before] = [id, older].map((x) => (x === undefined ? undefined : (this.made.get(x) ?? x)))
    const view = before === undefined || before === now ? texts[now!] : pairs[`${now}/${before}`]
    if (!view) throw missing('data_content')
    return full || older === undefined ? view : shortened(view)
  }

  /** Somebody has changed a value at the panel. The server fetches it a little later. */
  edit(d: Device) {
    this.waiting++
    setTimeout(() => void this.fetch(d.id, '').catch(() => {}), NOTICED)
  }

  async fetch(device: string, actor: string): Promise<Job> {
    const d = this.world.device(device)
    if (!(await this.has(device))) throw demoOnly()
    if (this.plant.isAway(device)) throw new Refusal(502, 'device_timeout')
    // When this file does not come, no order may be left waiting for it.
    await this.open()
    const active = this.world.jobs.find((j) => j.kind === 'data' && j.device_id === device && !j.finished_at)
    if (active) return active
    const job: Job = {
      id: newId(),
      kind: 'data',
      device_id: d.id,
      reason: actor ? 'manual' : 'schedule',
      actor,
      state: 'queued',
      done: 0,
      total: 0,
      step: '',
      error_kind: null,
      error_text: null,
      result: {},
      created_at: Date.now(),
      finished_at: null,
    }
    this.world.jobs.unshift(job)
    void this.work(job)
    return structuredClone(job)
  }

  private async work(job: Job) {
    const tell = () => this.world.publish({ type: 'job', data: structuredClone(job) })
    const { files } = await this.open()
    const all: DataFile[] = [...files.recipe, ...files.log]
    tell()
    for (const [i, f] of all.entries()) {
      Object.assign(job, { state: 'running', done: i, total: all.length, step: f.path })
      tell()
      await sleep(260)
    }
    const result = await this.take(job.device_id!)
    const now = Date.now()
    this.fetchedAt = now
    for (const f of all) f.seen_at = now
    Object.assign(job, { state: 'done', done: all.length, step: '', finished_at: now, result })
    tell()
    this.world.publish({ type: 'data', data: job.device_id! })
  }

  /** Stores the changed recipes under the moment at which they came, and tells of them. */
  private async take(device: string): Promise<DataWork> {
    const book = await this.open()
    const work: DataWork = { files: 0, bytes: 0, recipes: 0, logs: 0, gaps: [] }
    if (!this.waiting || !book.stock.length) return work
    this.waiting = 0
    const { file: id, content } = book.stock[this.turn++ % book.stock.length]!
    const file = book.files.recipe.find((f) => f.id === id)!
    const next = Math.max(...Object.values(book.details).flatMap((list) => list.map((c) => c.id)), 1000) + 1
    const fresh = { ...content, id: next, at: Date.now() }
    const change = { change: 'changed', content: next, file: id, older: file.latest?.id ?? null, path: file.path }
    this.made.set(next, content.id)
    book.details[id] = [fresh, ...(book.details[id] ?? [])]
    Object.assign(file, { latest: fresh, size: fresh.size, fetched_at: fresh.at, contents: file.contents + 1 })
    file.dates = [fresh.at, ...file.dates].slice(0, 40)
    const told = { all: 'changed', changes: [change], files: [file.path], number: 1, total: 1 }
    this.world.event(device, 'data.recipe_changed', 'warning', told)
    return { ...work, files: 1, bytes: fresh.size, recipes: 1 }
  }
}

/** Leaves out what is the same, except for three lines around every change. As `shorten` in `compare.rs`. */
function shortened(view: TextView): TextView {
  if (view.type !== 'lines') return view
  const isNear = view.rows.map((_, i) => view.rows.slice(Math.max(0, i - 3), i + 4).some((r) => r.kind !== 'same'))
  const rows: typeof view.rows = []
  for (const [i, r] of view.rows.entries()) {
    const last = rows.at(-1)
    if (isNear[i]) rows.push(r)
    else if (last?.kind === 'gap') last.count++
    else rows.push({ kind: 'gap', old: null, new: null, text: '', count: 1 })
  }
  return { ...view, rows }
}
