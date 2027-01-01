import { beforeEach, expect, test, vi } from 'vitest'
import type {
  Area,
  AuditEntry,
  BackupState,
  ComparedFile,
  Device,
  DeviceStatus,
  EventPage,
  Job,
  LiveIo,
  Placement,
  ScreenCheck,
  Version,
  WriteBackLook,
} from '../api/types'
import { demo } from './testing'

// The plant takes its time as a real one does, and the computer may be slow.
vi.setConfig({ testTimeout: 30_000, hookTimeout: 30_000 })

let it: Awaited<ReturnType<typeof demo>>
beforeEach(async () => {
  it = await demo()
  // The files are there before the clock is stopped.
  await it.server.fill()
})

const input = (area_id: string, more: Partial<Device> = {}) => ({
  area_id,
  name: 'Yeni PLC',
  asset_tag: 'PLC-900',
  model_id: 'siemens.s7-1500.cpu-1516-3',
  host: '192.168.7.7',
  driver: 's7',
  options: {},
  poll_seconds: 5,
  note: '',
  program: null,
  ...more,
})
const named = async (name: string) => (await it.ask<Device[]>('GET', '/devices')).find((d) => d.name === name)!
const lastEvents = async (id: string) => (await it.ask<EventPage>('GET', `/events?device=${id}&limit=20`)).events
const until = async (is: () => boolean) => {
  for (let i = 0; !is() && i < 400; i++) await new Promise((done) => setTimeout(done, 50))
  expect(is()).toBe(true)
}

test('a device is added, placed, moved and deleted', async () => {
  const line = await it.ask<Area>('POST', '/areas', { parent_id: null, name: ' Yeni hat ' })
  expect(line.name).toBe('Yeni hat')
  const d = await it.ask<Device>('POST', '/devices', input(line.id))
  expect(it.told.filter((m) => m.type === 'inventory')).toHaveLength(2)
  await it.ask('POST', '/placements', [{ area_id: line.id, device_id: d.id, x: 10, y: 20 }])
  const spots = () => it.ask<Placement[]>('GET', '/placements').then((all) => all.filter((p) => p.device_id === d.id))
  expect(await spots()).toEqual([{ area_id: line.id, device_id: d.id, x: 10, y: 20 }])

  const status = await it.ask<DeviceStatus>('POST', `/devices/${d.id}/check`)
  expect(status).toMatchObject({ condition: 'ok', mode: 'run' })
  expect(status.diagnostics.map((x) => x.code)).toEqual(['DEMO'])
  expect(await it.refused('POST', `/devices/${d.id}/backup`, {})).toBe('403 demo_only')

  expect(await it.refused('DELETE', `/areas/${line.id}`)).toBe('409 area_not_empty')
  const other = await it.ask<Area>('POST', '/areas', { parent_id: null, name: 'Başka' })
  await it.ask('PUT', `/devices/${d.id}`, input(other.id, { name: 'Taşındı' }))
  expect(await spots()).toEqual([])
  expect(await it.refused('POST', '/placements', [{ area_id: line.id, device_id: d.id, x: 1, y: 1 }])).toBe(
    '422 invalid_placement',
  )

  await it.ask('DELETE', `/devices/${d.id}`)
  expect(await it.refused('GET', `/devices/${d.id}`)).toBe('404 not_found')
  await it.ask('DELETE', `/areas/${line.id}`)
  expect((await it.ask<Area[]>('GET', '/areas')).some((a) => a.id === line.id)).toBe(false)
  const entries = await it.ask<AuditEntry[]>('GET', '/audit?limit=100')
  const actions = entries.slice(0, 8).map((a) => a.action)
  expect(actions).toContain('device.create')
  expect(actions).toContain('area.delete')
  // The numbers of the chain have no gap, not even between the recorded entries and those of the visitor.
  expect(entries.map((e) => e.id)).toEqual(entries.map((_, i) => entries.length - i))
})

test('names and models are checked', async () => {
  const [area] = await it.ask<Area[]>('GET', '/areas')
  expect(await it.refused('POST', '/areas', { parent_id: null, name: '  ' })).toBe('422 invalid_name')
  expect(await it.refused('POST', '/devices', input(area!.id, { model_id: 'none' }))).toBe('422 invalid_model')
})

test('inputs and outputs of an added device are counted as its maker counts', async () => {
  const [area] = await it.ask<Area[]>('GET', '/areas')
  const d = await it.ask<Device>('POST', '/devices', input(area!.id, { options: { io: 'I0.0:10, Q0.0:2' } }))
  const { report } = await it.ask<LiveIo>('GET', `/devices/${d.id}/io`)
  expect(report.points.map((p) => p.address).slice(6)).toEqual(['I0.6', 'I0.7', 'I1.0', 'I1.1', 'Q0.0', 'Q0.1'])
  expect(report.points.at(-1)!.direction).toBe('output')
})

test('a backup runs through its steps', async () => {
  const cpu = await named('Dolum PLC')
  const job = await it.ask<Job>('POST', `/devices/${cpu.id}/backup`, { note: '' })
  expect(job.state).toBe('queued')
  const steps = () => it.told.flatMap((m) => (m.type === 'job' && m.data.id === job.id ? [m.data] : []))
  await until(() => steps().at(-1)?.state === 'done')
  expect(steps().filter((s) => s.state === 'running' && s.step).length).toBeGreaterThan(1)
  expect(steps().at(-1)!.result).toEqual({ unchanged: true })
  const state = (await it.ask<BackupState[]>('GET', '/backups')).find((b) => b.device_id === cpu.id)!
  expect(Date.now() - state.checked_at!).toBeLessThan(5000)
})

test('a device that is deleted during its backup is not heard of again', async () => {
  const cpu = await named('Dolum PLC')
  await it.ask('POST', `/devices/${cpu.id}/backup`, { note: '' })
  await until(() => it.told.some((m) => m.type === 'job' && m.data.step !== ''))
  await it.ask('DELETE', `/devices/${cpu.id}`)
  it.told.length = 0
  await new Promise((done) => setTimeout(done, 1500))
  expect(it.told).toEqual([])
  expect((await it.ask<Job[]>('GET', '/jobs')).filter((j) => j.device_id === cpu.id)).toEqual([])
})

test('a program that is changed from outside becomes a version and an event', async () => {
  const cpu = await named('Dolum PLC')
  const before = await it.ask<Version[]>('GET', `/devices/${cpu.id}/versions`)
  for (const _ of [1, 2, 3, 4]) {
    const known = (await it.ask<Version[]>('GET', `/devices/${cpu.id}/versions`)).length
    it.told.length = 0
    await it.ask('POST', `/demo/${cpu.host}`, 'edit_program')
    await until(() => it.told.some((m) => m.type === 'job' && m.data.state === 'done'))
    const versions = await it.ask<Version[]>('GET', `/devices/${cpu.id}/versions`)
    expect(versions).toHaveLength(known + 1)
    expect(versions[0]!.number).toBeGreaterThan(versions[1]!.number)
    expect(versions[0]!.changes.total).toBeGreaterThan(0)
    const compared = await it.ask<unknown[]>('GET', `/versions/${versions[0]!.id}/compare/${versions[1]!.id}`)
    expect(compared).toHaveLength(versions[0]!.changes.total)
    const [event] = await lastEvents(cpu.id)
    expect(event).toMatchObject({ kind: 'program.changed', severity: 'warning' })
    expect(it.told.some((m) => m.type === 'event')).toBe(true)
  }
  const after = await it.ask<Version[]>('GET', `/devices/${cpu.id}/versions`)
  expect(after).toHaveLength(before.length + 4)
}, 60_000)

test('a recipe that is changed at the panel is fetched, told and compared', async () => {
  const panel = await named('Şurup paneli')
  await it.ask('POST', `/demo/${panel.host}`, 'edit_recipe')
  await until(() => it.told.some((m) => m.type === 'event'))
  const [event] = await lastEvents(panel.id)
  expect(event).toMatchObject({ kind: 'data.recipe_changed', severity: 'warning' })
  const { changes } = event!.data as unknown as { changes: { content: number; older: number }[] }
  const text = `/data-contents/${changes[0]!.content}/text?older=${changes[0]!.older}&full=false`
  const { rows } = await it.ask<{ rows: { kind: string }[] }>('GET', text)
  expect(rows.some((r) => r.kind === 'added')).toBe(true)
})

/** Restores the older of the two versions and tells how it ended. */
async function goBack(name: string) {
  const d = await named(name)
  const before = await it.ask<Version[]>('GET', `/devices/${d.id}/versions`)
  const old = before.at(-1)!
  const path = `/versions/${old.id}/restore`
  const look = await it.ask<WriteBackLook>('GET', path)
  const input = { device_name: d.name, safety: true, same_device: true, note: 'Eski ayar daha iyiydi' }
  const job = await it.ask<Job>('POST', path, input)
  await until(() => it.told.some((m) => m.type === 'job' && m.data.id === job.id && m.data.finished_at))
  const end = (await it.ask<Job[]>('GET', '/jobs')).find((j) => j.id === job.id)!
  const after = await it.ask<Version[]>('GET', `/devices/${d.id}/versions`)
  return { d, old, before, look, end, after }
}

test('an older program goes back with the software on the engineering computer', async () => {
  const { d, old, before, look, end, after } = await goBack('Streç PLC')
  expect(look).toMatchObject({ way: 'program', program: 'Streç hattı yükleme', doubts: [] })
  expect(end.result).toMatchObject({ number: old.number, before: before[0]!.number, end: 'done', check: 'same' })
  expect(after).toHaveLength(before.length + 1)
  expect(after[0]).toMatchObject({ reason: 'restore', note: 'Eski ayar daha iyiydi', stream: 'device' })
  // What the newest version added is what went now.
  const files = (path: string) => it.ask<ComparedFile[]>('GET', path)
  const there = await files(`/versions/${before[0]!.id}/compare/${old.id}`)
  const back = await files(`/versions/${after[0]!.id}/compare/${before[0]!.id}`)
  expect(back.map((f) => f.path)).toEqual(there.map((f) => f.path))
  expect(back[0]!.new_size).toBe(there[0]!.old_size)
  const [event] = await lastEvents(d.id)
  expect(event).toMatchObject({ kind: 'program.restored', severity: 'info', data: { number: old.number } })
}, 20_000)

test('the present program is saved before the flows are replaced', async () => {
  const d = await named('Dolum akışları')
  await it.ask('POST', `/demo/${d.host}`, 'edit_program')
  const { before, look, end, after } = await goBack('Dolum akışları')
  expect(look.way).toBe('protocol')
  expect(look.warnings.length).toBeGreaterThan(0)
  expect(after.slice(0, 2).map((v) => v.reason)).toEqual(['restore', 'before_restore'])
  expect(after).toHaveLength(before.length + 2)
  expect(end.result).toMatchObject({ before: after[1]!.number })
}, 20_000)

test('nothing is restored without a way, a name and the word that the machine is safe', async () => {
  const cpu = await named('Dolum PLC')
  const [newest] = await it.ask<Version[]>('GET', `/devices/${cpu.id}/versions`)
  const path = `/versions/${newest!.id}/restore`
  const good = { device_name: cpu.name, safety: true, same_device: true }
  expect(await it.refused('POST', path, { ...good, device_name: 'x' })).toBe('422 restore_name_mismatch')
  expect(await it.refused('POST', path, { ...good, safety: false })).toBe('422 restore_safety_needed')
  expect(await it.refused('POST', path, good)).toBe('409 restore_no_way')
})

test('a program that was not recorded is refused by the demo and not by the program', async () => {
  const cpu = await named('Koli PLC')
  expect(await it.refused('POST', `/devices/${cpu.id}/backup`, { note: '' })).toBe('403 demo_only')
})

test('a stop, a fault and a lost cable are told', async () => {
  const cpu = await named('Dolum PLC')
  const press = async (action: string) => {
    await it.ask('POST', `/demo/${cpu.host}`, action)
    return it.ask<DeviceStatus>('POST', `/devices/${cpu.id}/check`)
  }
  const newest = async () => (await lastEvents(cpu.id))[0]!.kind
  await press('run')
  expect((await press('stop')).mode).toBe('stop')
  expect(await newest()).toBe('device.mode')
  await press('run')
  expect((await press('fault')).condition).toBe('fault')
  expect((await lastEvents(cpu.id)).slice(0, 2).map((e) => e.kind)).toContain('device.fault')
  await press('clear')
  expect((await press('run')).condition).toBe('ok')
  expect((await press('disconnect')).condition).toBe('offline')
  expect(await newest()).toBe('device.offline')
  expect(await it.refused('GET', `/devices/${cpu.id}/io`)).toBe('502 device_timeout')
  expect((await press('connect')).condition).toBe('ok')
  expect((await lastEvents(cpu.id)).slice(0, 3).map((e) => e.kind)).toContain('device.online')
  expect(await it.refused('POST', `/demo/${cpu.host}`, 'explode')).toBe('422 invalid_action')
})

test('every button of the plant can be pressed', async () => {
  const demos = await it.ask<{ host: string; actions: string[] }[]>('GET', '/demo')
  expect(demos.length).toBeGreaterThan(15)
  for (const { host, actions } of demos)
    for (const action of actions)
      expect(await it.refused('POST', `/demo/${host}`, action), `${host} ${action}`).toMatch(/^answered$|demo_only/)
  const asked = (await it.ask<Device[]>('GET', '/devices')).filter((d) => d.driver && d.host)
  const answers = await Promise.all(asked.map((d) => it.ask<DeviceStatus>('POST', `/devices/${d.id}/check`)))
  expect(answers.map((s) => s.device_id)).toEqual(asked.map((d) => d.id))
})

test('a panel whose VNC is switched off says so, and is back afterwards', async () => {
  const { id } = await named('Dolum paneli')
  const found = async (action: string) => {
    await it.ask('POST', '/demo/127.77.0.13', action)
    return (await it.ask<ScreenCheck>('POST', `/devices/${id}/screen/check`)).finding
  }
  expect(await found('screen_off')).toBe('off')
  expect(await found('screen_on')).toBe('ready')
})

test('a broker that is gone is told once', async () => {
  const [host] = (await it.ask<{ host: string; name: string }[]>('GET', '/demo')).filter((d) => d.host.endsWith('.45'))
  await it.ask('POST', `/demo/${host!.host}`, 'disconnect')
  expect(await it.ask<string[]>('GET', '/ways')).not.toEqual([])
  const net = await named('Soğuk depo')
  const lost = await it.ask<DeviceStatus>('POST', `/devices/${net.id}/check`)
  expect(lost.condition).toBe('unknown')
  expect(lost.diagnostics[0]!.text.en).toContain('closed the connection')
  await it.ask('POST', `/demo/${host!.host}`, 'connect')
  expect(await it.ask<string[]>('GET', '/ways')).toEqual([])
  const { events } = await it.ask<EventPage>('GET', '/events?limit=10')
  expect(events.filter((e) => e.kind === 'way.lost')).toHaveLength(1)
  expect(events.filter((e) => e.kind === 'way.back')).toHaveLength(1)
})

test('events are marked as seen and signing out closes the door', async () => {
  const { events } = await it.ask<EventPage>('GET', '/events?limit=200')
  const open = events.filter((e) => !e.acknowledged_at).map((e) => e.id)
  await it.ask('POST', '/events/ack', open)
  const again = await it.ask<EventPage>('GET', '/events?limit=200')
  expect(again.events.every((e) => e.acknowledged_at)).toBe(true)
  expect(it.told.some((m) => m.type === 'seen')).toBe(true)

  await it.ask('POST', '/auth/logout')
  expect(await it.ask('GET', '/state')).toMatchObject({ user: null })
  expect(await it.refused('GET', '/devices')).toBe('401 login_required')
  await it.ask('POST', '/auth/login', { username: 'Ziyaretçi', password: 'x' })
  expect(await it.ask('GET', '/state')).toMatchObject({ user: { name: 'Ziyaretçi', role: 'admin' } })
  const users = await it.ask<{ name: string; last_login: number | null }[]>('GET', '/users')
  expect(Date.now() - users.find((u) => u.name === 'Ziyaretçi')!.last_login!).toBeLessThan(5000)
})

test('a form that was opened in English and saved renames nothing', async () => {
  it.speaks.lang = 'en'
  const [d] = await it.ask<Device[]>('GET', '/devices')
  await it.ask('PUT', `/devices/${d!.id}`, d)
  expect((await it.ask<Device>('GET', `/devices/${d!.id}`)).name).toBe(d!.name)
  it.speaks.lang = 'tr'
  expect((await it.ask<Device>('GET', `/devices/${d!.id}`)).name).not.toBe(d!.name)
})

test('the drawing of a floor stays in the page', async () => {
  const [area] = await it.ask<Area[]>('GET', '/areas')
  const image = new Blob(['x'], { type: 'image/png' })
  const with_ = await it.ask<Area>('PUT', `/areas/${area!.id}/plan?width=4000&height=2000`, image)
  expect(await it.ask('GET', `/plans/${with_.plan_image}`)).toBeInstanceOf(Blob)
  expect(await it.refused('PUT', `/areas/${area!.id}/plan?width=1&height=1`, new Blob(['x']))).toBe('422 invalid_image')
})
