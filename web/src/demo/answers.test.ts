import { beforeAll, expect, test, vi } from 'vitest'
import type {
  BackupPolicy,
  BackupState,
  Device,
  DeviceData,
  DeviceScreen,
  EventPage,
  LibraryData,
  LiveIo,
  LoadLook,
  Sample,
  TextView,
  Version,
  VersionDetail,
} from '../api/types'
import type { DataFileDetail } from '../api/types/DataFileDetail'
import type { DataFilePage } from '../api/types/DataFilePage'
import { demo } from './testing'

// The whole library is read first, and the computer may be slow.
vi.setConfig({ testTimeout: 30_000, hookTimeout: 30_000 })

let it: Awaited<ReturnType<typeof demo>>
let devices: Device[]
beforeAll(async () => {
  it = await demo()
  devices = await it.ask('GET', '/devices')
})

test('every address of the lists is answered', async () => {
  const lists = [
    ...[
      '/areas',
      '/devices',
      '/placements',
      '/status',
      '/backups',
      '/jobs',
      '/demo',
      '/watches',
      '/bridges',
      '/copies',
    ],
    ...['/ways', '/drivers', '/users', '/audit?limit=100'],
  ]
  for (const path of lists) expect(await it.ask('GET', path), path).toBeInstanceOf(Array)
  const objects = [
    ...['/state', '/backups/policy', '/screens/policy', '/update', '/network', '/about', '/restore', '/cards'],
    ...['/audit/verify', '/library', '/formats', '/load/trust'],
  ]
  for (const path of objects) expect(await it.ask('GET', path), path).toBeTypeOf('object')
  const { events, waiting } = await it.ask<EventPage>('GET', '/events?limit=5')
  expect(events).toHaveLength(5)
  expect(waiting.every((e) => e.id < events[4]!.id && e.severity !== 'info')).toBe(true)
  expect(await it.ask('GET', '/about/licences/agpl')).toBeInstanceOf(Blob)
})

test('every device of the plant has all its pages', async () => {
  expect(devices.length).toBeGreaterThan(20)
  for (const { id, name } of devices) {
    expect(await it.ask<Device>('GET', `/devices/${id}`), name).toMatchObject({ id })
    const samples = await it.ask<Sample[]>('GET', `/devices/${id}/samples?hours=24`)
    expect(samples.length, name).toBeGreaterThan(100)
    const screen = await it.ask<DeviceScreen>('GET', `/devices/${id}/screen`)
    expect(screen.settings.seats, name).toBeGreaterThan(0)
    const data = await it.ask<DeviceData>('GET', `/devices/${id}/data`)
    expect(data.totals.contents, name).toBeGreaterThanOrEqual(0)
    for (const path of ['copies', 'versions'])
      expect(await it.ask('GET', `/devices/${id}/${path}`), name).toBeInstanceOf(Array)
    expect(await it.ask('GET', `/devices/${id}/card-images`), name).toHaveProperty('images')
    expect(await it.ask('GET', `/devices/${id}/running`), name).not.toBeUndefined()
    const look = await it.ask<LoadLook>('GET', `/devices/${id}/load?version=any`)
    expect(look.doubts, name).toEqual([{ code: 'demo_only', detail: '' }])
    const io = await it.refused('GET', `/devices/${id}/io`)
    expect(io, name).toMatch(/^(answered|\d\d\d (io_|device_|not_))/)
  }
})

test('every text of every version can be read, alone and beside the one before', async () => {
  let read = 0
  for (const { id, name } of devices) {
    const versions = await it.ask<Version[]>('GET', `/devices/${id}/versions`)
    for (const v of versions) {
      const { texts, files } = await it.ask<VersionDetail>('GET', `/versions/${v.id}`)
      expect(files.length, name).toBeGreaterThan(0)
      const older = versions.find((x) => x.stream === v.stream && x.number < v.number)
      if (older) expect(await it.ask('GET', `/versions/${v.id}/compare/${older.id}`), name).toBeInstanceOf(Array)
      for (const { file, path } of texts) {
        const query = new URLSearchParams({ file, path, full: 'true' })
        const alone = await it.ask<TextView>('GET', `/versions/${v.id}/text?${query}`)
        expect(alone.type, `${name} ${path}`).toMatch(/^(lines|ladder)$/)
        if (!older) continue
        for (const full of ['true', 'false']) {
          query.set('older', older.id)
          query.set('full', full)
          const both = await it.ask<TextView>('GET', `/versions/${v.id}/text?${query}`)
          if (full === 'true' && both.type === 'lines')
            expect(
              both.rows.every((r) => r.kind !== 'gap'),
              path,
            ).toBe(true)
          read++
        }
      }
    }
  }
  expect(read).toBeGreaterThan(20)
})

test('the recipes of the panel can be read and compared', async () => {
  const panel = devices.find((d) => d.name === 'Şurup paneli')!
  for (const kind of ['recipe', 'log']) {
    const { files, total } = await it.ask<DataFilePage>('GET', `/devices/${panel.id}/data/files?kind=${kind}&limit=50`)
    expect(files.length).toBe(total)
    for (const f of files) {
      const { contents } = await it.ask<DataFileDetail>('GET', `/data-files/${f.id}`)
      for (const [i, c] of contents.entries()) {
        expect(await it.ask<TextView>('GET', `/data-contents/${c.id}/text?full=true`)).toHaveProperty('rows')
        const older = contents[i + 1]
        if (older)
          expect(
            await it.ask<TextView>('GET', `/data-contents/${c.id}/text?older=${older.id}&full=false`),
          ).toHaveProperty('rows')
      }
    }
  }
})

test('inputs and outputs move', async () => {
  const cpu = devices.find((d) => d.name === 'Dolum PLC')!
  const begin = Date.now()
  const clock = vi.spyOn(Date, 'now')
  const seen = new Set<string>()
  for (let second = 0; second < 60; second += 2) {
    clock.mockReturnValue(begin + second * 1000)
    const { report } = await it.ask<LiveIo>('GET', `/devices/${cpu.id}/io`)
    expect(report.points.some((p) => p.direction === 'input' && p.value === 1)).toBe(true)
    seen.add(report.points.map((p) => p.value).join())
  }
  clock.mockRestore()
  expect(seen.size).toBeGreaterThan(10)
})

test('everything seems to have happened just now', async () => {
  const { events } = await it.ask<EventPage>('GET', '/events?limit=1')
  const age = Date.now() - events[0]!.at
  expect(age).toBeGreaterThan(-60_000)
  expect(age).toBeLessThan(3_600_000)
})

test('every device was looked at within the minutes that the settings promise', async () => {
  const { check_minutes } = await it.ask<BackupPolicy>('GET', '/backups/policy')
  const states = (await it.ask<BackupState[]>('GET', '/backups')).filter((s) => s.checked_at)
  expect(states.length).toBeGreaterThan(5)
  for (const { checked_at, verified_at } of states) {
    expect(Date.now() - checked_at!).toBeLessThanOrEqual(check_minutes * 60_000)
    expect(checked_at!).toBeLessThanOrEqual(Date.now())
    if (verified_at) expect(Date.now() - verified_at).toBeLessThan(25 * 3_600_000)
  }
})

test('every alarm that is over lasted a while', async () => {
  const { events } = await it.ask<EventPage>('GET', '/events?limit=500')
  const lasted = events.flatMap(({ data }) => (data as { after_ms?: number } | null)?.after_ms ?? [])
  expect(Math.min(...lasted)).toBeGreaterThan(10_000)
})

test('an address that nobody knows is a refusal and not a crash', async () => {
  expect(await it.refused('GET', '/nowhere')).toBe('404 not_found')
  expect(await it.refused('GET', '/devices/x/versions')).toBe('404 not_found')
  expect(await it.refused('GET', '/versions/x')).toBe('404 not_found')
  expect(await it.refused('GET', '/versions/x/zip')).toBe('403 demo_only')
  for (const path of [
    '/users',
    '/copies',
    '/bridges',
    '/restore',
    '/update/check',
    '/recovery-code',
    '/brokers/search',
  ])
    expect(await it.refused('POST', path, {}), path).toBe('403 demo_only')
  expect(await it.refused('PUT', '/network', {})).toBe('403 demo_only')
  expect(await it.refused('DELETE', `/users/${devices[0]!.id}`)).toBe('403 demo_only')
})

test('in English the plant has English names', async () => {
  it.speaks.lang = 'en'
  const TURKISH = /[çğışöüÇĞİŞÖÜ]/
  const names = [...(await it.ask<Device[]>('GET', '/devices')), ...(await it.ask<{ name: string }[]>('GET', '/areas'))]
  expect(names.map((x) => x.name).filter((n) => TURKISH.test(n))).toEqual([])
  const { events } = await it.ask<EventPage>('GET', '/events?limit=500')
  // Findings have both languages in them; everything else has only one.
  const words = JSON.stringify(events, (key, value) => (key === 'text' ? undefined : value))
  expect(words.match(/"[^"]*[çğışöüÇĞİŞÖÜ][^"]*"/g) ?? []).toEqual([])
  it.speaks.lang = 'tr'
})

test('the whole library knows every model of the plant', async () => {
  await it.server.fill()
  const { vendors } = await it.ask<LibraryData>('GET', '/library')
  const ids = new Set(vendors.flatMap((v) => v.families.flatMap((f) => f.models.map((m) => m.id))))
  expect(ids.size).toBeGreaterThan(1000)
  for (const d of devices) expect(ids.has(d.model_id), d.model_id).toBe(true)
  expect(it.told.at(-1)).toEqual({ type: 'resync' })
})
