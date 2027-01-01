import type { BackupState, Device, Job, Reason, Version } from '../api/types'
import { fetched } from './engineering'
import type { Plant } from './plant'
import { type Program, program, type Unit, units } from './recorded'
import { demoOnly, missing, Refusal } from './refusal'
import { newId, type World } from './world'

const sleep = (ms: number) => new Promise((done) => setTimeout(done, ms))

/** From the press on the button until the server has noticed the other program. */
const NOTICED = 2500
/** The longest that a backup may take, however many files it has. */
const PATIENCE = 3500

/** The histories of the devices, and the backups that make them longer. */
export class Archive {
  private readonly books = new Map<string, Promise<Program>>()
  /** Versions that were made on this page, and the recorded ones whose content they have. */
  private readonly made = new Map<string, string>()
  /** The version whose content the device has now. */
  private readonly runs = new Map<string, Version>()
  private readonly turns = new Map<string, number>()

  constructor(
    private readonly world: World,
    private readonly plant: Plant,
  ) {}

  /** The history of a device. Those of the visitor and of devices that give no program have none. */
  book(device: string): Promise<Program> | undefined {
    const file = this.world.base.programs[device]
    if (!file) return undefined
    let book = this.books.get(device)
    if (!book) {
      book = program(file).then((p) => ({ ...p, versions: fetched(this.world.base, device, p.versions) }))
      this.books.set(device, book)
      // The next one who asks tries again.
      book.catch(() => this.books.delete(device))
    }
    return book
  }

  async versions(device: string): Promise<Version[]> {
    this.world.device(device)
    return (await this.book(device))?.versions ?? []
  }

  /** A version, its history and the name of its content there. */
  async find(id: string): Promise<{ book: Program; version: Version; content: string }> {
    for (const device of Object.keys(this.world.base.programs)) {
      const book = await this.book(device)
      const version = book?.versions.find((v) => v.id === id)
      if (book && version) return { book, version, content: this.content(version) }
    }
    throw missing('version')
  }

  /** Puts the next of the recorded changes into the device. The server looks a little later. */
  async edit(d: Device, unit: Unit) {
    const book = await this.book(d.id)
    const turn = this.turns.get(d.id) ?? 0
    this.turns.set(d.id, turn + 1)
    const state = this.world.backups.get(d.id)
    if (book?.stock.length) {
      this.runs.set(d.id, book.stock[turn % book.stock.length]!)
      setTimeout(() => {
        const isFree = this.isThere(d) && !this.plant.isAway(d.id) && !this.active(d.id)
        if (state?.automatic && isFree) this.begin(d, 'change', '', '')
      }, NOTICED)
      return
    }
    const { edited } = unit
    if (!edited || !state) return
    setTimeout(() => {
      if (!this.isThere(d) || this.plant.isAway(d.id)) return
      const now = Date.now()
      Object.assign(state, { checked_at: now, changed_at: now, change_is_sure: edited.kind === 'program.replaced' })
      this.world.publish({ type: 'history', data: d.id })
      this.world.event(d.id, edited.kind, edited.severity, edited.data as never)
    }, NOTICED)
  }

  /** The visitor may have deleted it meanwhile. */
  isThere({ id }: Device) {
    return this.world.devices.some((d) => d.id === id)
  }

  /** The states after the rounds of the server: it looks every few minutes and reads the programs every night. */
  states(): BackupState[] {
    const { daily_at, check_minutes } = this.world.base['backups/policy']
    const now = Date.now()
    const night = new Date(now)
    night.setHours(0, daily_at, 0, 0)
    if (night.getTime() > now) night.setDate(night.getDate() - 1)
    // The devices have their turns one after the other.
    return [...this.world.backups.values()].map((s, i) => {
      if (!s.automatic || !s.checked_at || this.plant.isAway(s.device_id)) return s
      const looked = now - ((now + i * 47_000) % (check_minutes * 60_000))
      const read = Math.min(night.getTime() + i * 20_000, now)
      const isOld = !!s.verified_at && !s.failures && s.verified_at < read
      return { ...s, checked_at: Math.max(s.checked_at, looked), verified_at: isOld ? read : s.verified_at }
    })
  }

  active(device: string) {
    return this.world.jobs.find((j) => j.device_id === device && !j.finished_at)
  }

  /** Orders a backup, or hands out the one that is already under way. */
  start(device: string, actor: string, note: string): Job {
    const d = this.world.device(device)
    if (!d.host) throw new Refusal(409, 'not_monitored')
    if (!this.plant.isOurs(device)) throw demoOnly()
    if (device === this.board()) throw new Refusal(409, 'program_not_read')
    // OTCenter reads more programs than were recorded, for instance that of an S7-1500 in STOP.
    if (!this.world.base.programs[device]) throw demoOnly()
    return this.active(device) ?? this.begin(d, 'manual', actor, note)
  }

  /** The history of the ESP32 board holds files that somebody has stored. The board gives none back. */
  private board() {
    return this.world.devices.find((d) => d.driver === 'otc-node')?.id
  }

  private begin(d: Device, reason: Reason, actor: string, note: string): Job {
    const job: Job = {
      id: newId(),
      kind: 'backup',
      device_id: d.id,
      reason,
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
    this.tell(job)
    this.work(d, job, note).catch(() => {
      // A file of the page did not come. Without an end the button would wait for ever.
      const why = { error_kind: 'io' as const, error_text: 'a file of the demo did not arrive' }
      Object.assign(job, { state: 'failed', step: '', finished_at: Date.now(), ...why })
      this.tell(job)
    })
    return structuredClone(job)
  }

  tell(job: Job) {
    this.world.publish({ type: 'job', data: structuredClone(job) })
  }

  private async work(d: Device, job: Job, note: string) {
    const book = (await this.book(d.id))!
    const last = book.versions.find((v) => v.stream === 'device')!
    const runs = this.runs.get(d.id) ?? last
    await sleep(250)
    if (!this.isThere(d)) return
    Object.assign(job, { state: 'running' })
    this.tell(job)
    const site = this.plant.site(d.id)
    const files = book.details[this.content(runs)]!.files
    if (!site?.isAway && !site?.isProtected)
      for (const [i, f] of files.entries()) {
        if (!this.isThere(d)) return
        Object.assign(job, { done: i, total: files.length, step: f.path })
        this.tell(job)
        await sleep(Math.min(280, PATIENCE / files.length))
      }
    if (!this.isThere(d)) return
    if (site?.isAway || site?.isProtected) await this.fail(d, job, site.isAway)
    else await this.keep(d, job, note, files.length)
  }

  private async fail(d: Device, job: Job, isAway: boolean) {
    await sleep(900)
    const { protected: refused } = await units()
    if (!this.isThere(d)) return
    const why = isAway
      ? { error_kind: 'timeout' as const, error_text: 'device did not answer in time' }
      : { error_kind: refused.error_kind, error_text: refused.error_text }
    const now = Date.now()
    Object.assign(job, { state: 'failed', step: '', finished_at: now, ...why })
    const state = this.world.backups.get(d.id)!
    const isNews = state.failures === 0
    Object.assign(state, { tried_at: now, failures: state.failures + 1, ...why })
    this.tell(job)
    this.world.publish({ type: 'history', data: d.id })
    if (isNews) this.world.event(d.id, 'backup.failed', 'warning', { error: why.error_kind })
  }

  /** The name of the recorded content that a version has. */
  private content({ id }: Version) {
    return this.made.get(id) ?? id
  }

  /** From now on the device holds what this version holds. */
  load(v: Version) {
    this.runs.set(v.device_id, v)
  }

  /** Reads the device. Nothing comes back when it still holds what was stored last. */
  async store(d: Device, { reason, actor, note }: { reason: Reason; actor: string; note: string }) {
    const book = (await this.book(d.id))!
    const last = book.versions.find((v) => v.stream === 'device')!
    const runs = this.runs.get(d.id) ?? last
    const now = Date.now()
    const state = this.world.backups.get(d.id)!
    Object.assign(state, { checked_at: now, verified_at: now, tried_at: now, failures: 0 })
    Object.assign(state, { error_kind: null, error_text: null, changed_at: null })
    const content = this.content(runs)
    if (this.content(last) === content) return undefined
    const changed = compared(book, content, this.content(last))
    const version: Version = {
      ...runs,
      id: newId(),
      number: Math.max(...book.versions.map((v) => v.number)) + 1,
      at: now,
      reason,
      actor,
      note,
      approved_by: null,
      approved_at: null,
      changes: { files: changed.map(({ path, kind, logic }) => ({ path, kind, logic })), total: changed.length },
    }
    this.made.set(version.id, content)
    book.versions.unshift(version)
    Object.assign(state, { device_version: version.number, device_version_at: now })
    return version
  }

  private async keep(d: Device, job: Job, note: string, files: number) {
    const version = await this.store(d, { reason: job.reason, actor: job.actor, note })
    const result = version ? { version: version.id, number: version.number } : { unchanged: true }
    Object.assign(job, { state: 'done', done: files, total: files, step: '', finished_at: Date.now(), result })
    this.world.publish({ type: 'history', data: d.id })
    if (version) {
      const { id, number, changes } = version
      const paths = changes.files.slice(0, 5).map((f) => f.path)
      this.world.event(d.id, 'program.changed', 'warning', { number, version: id, files: paths, total: changes.total })
    }
    this.tell(job)
  }
}

/** Two contents that were compared when the demo was recorded. */
export function compared(book: Program, newer: string, older: string) {
  const files = book.compared[`${newer}/${older}`]
  if (files) return files
  const back = book.compared[`${older}/${newer}`]
  if (!back) throw demoOnly()
  const kind = { added: 'removed', removed: 'added', changed: 'changed' } as const
  return back.map((f) => ({
    ...f,
    kind: kind[f.kind],
    old_size: f.new_size,
    new_size: f.old_size,
    texts: f.texts.map((t) => ({ ...t, kind: kind[t.kind] })),
  }))
}
