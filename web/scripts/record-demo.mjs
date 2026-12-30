/**
 * Records what the demo on the web begins with: node scripts/record-demo.mjs [folder] [server.exe]
 *
 * Starts a fresh server with its own data folder, sets it up with the virtual plant, lets things happen
 * there, and writes the answers to src/demo/recorded. Takes about twenty minutes. Nothing of the computer
 * that records may stay in the files; the last step looks for it.
 */
import { spawn } from 'node:child_process'
import { copyFileSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { homedir, hostname, networkInterfaces, tmpdir, userInfo } from 'node:os'
import { basename, dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isDeepStrictEqual } from 'node:util'
import { gzipSync } from 'node:zlib'
import { asServed } from '../src/demo/served.ts'
import { project } from './record-project.mjs'
import { useScreen } from './record-screen.mjs'

const web = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const root = resolve(web, '..')
const out = join(web, 'src/demo/recorded')
const PORT = 8481
const folder = process.argv[2] ? resolve(process.argv[2]) : mkdtempSync(join(tmpdir(), 'otcenter-demo-'))
const exe = process.argv[3] ? resolve(process.argv[3]) : join(root, 'target/debug/otcenter.exe')
const [data, second] = [join(folder, 'server'), join(folder, 'second')]
/** What the visitor reads in place of the two folders. */
const NEUTRAL = { data: 'C:\\ProgramData\\OTCenter', second: '\\\\yedek\\otcenter', address: '192.168.1.20' }

const sleep = (ms) => new Promise((done) => setTimeout(done, ms))
const secret = () => crypto.randomUUID()

// --- The server ---

for (const old of [data, second]) rmSync(old, { recursive: true, force: true })
mkdirSync(second, { recursive: true })
// Runs from a copy, so that the program can be built meanwhile.
const program = join(folder, basename(exe))
copyFileSync(exe, program)
const server = spawn(program, ['--data', data, 'run', '--listen', `127.0.0.1:${PORT}`], { stdio: 'ignore' })
process.on('exit', () => server.kill())

const cookies = new Map()
async function call(method, path, body, { as = 'demo', raw = false } = {}) {
  const headers = { 'X-OTC': '1', cookie: cookies.get(as) ?? '' }
  const isForm = body instanceof FormData
  if (body !== undefined && !isForm) headers['content-type'] = 'application/json'
  const res = await fetch(`http://127.0.0.1:${PORT}/api/v1${path}`, {
    method,
    headers,
    body: body === undefined || isForm ? body : JSON.stringify(body),
  })
  const cookie = res.headers.get('set-cookie')?.split(';')[0]
  if (cookie) cookies.set(path === '/auth/login' ? body.username : as, cookie)
  const text = await res.text()
  const value = text && res.headers.get('content-type')?.includes('json') ? JSON.parse(text) : text
  if (!res.ok && !raw) throw new Error(`${method} ${path}: ${res.status} ${text}`)
  return raw ? { status: res.status, value } : value
}
const get = (path) => call('GET', path)

async function until(what, isTrue, seconds = 90) {
  for (const end = Date.now() + seconds * 1000; Date.now() < end; ) {
    const value = await isTrue()
    if (value) return value
    await sleep(500)
  }
  throw new Error(`waited in vain: ${what}`)
}

await until('the server', () => fetch(`http://127.0.0.1:${PORT}/api/v1/state`).catch(() => undefined))

// --- The story ---

/** Real time and how many minutes before "now" it is told. */
const chapters = []
const chapter = (ago, name) => {
  chapters.push({ at: Date.now(), ago: ago * 60_000 })
  console.log(`${String(ago).padStart(6)} min  ${name}`)
}

chapter(12_960, 'setup')
const password = secret()
await call('POST', '/setup', {
  ...{ username: 'demo', name: 'Demo Yönetici', password, plant: 'Demo fabrika' },
  ...{ areas: [], storage: '', demo: true },
})
// The recorder asks nobody on the internet.
await call('PUT', '/update/settings', { checks: false, installs: false, install_at: '03:00' })

const devices = () => get('/devices')
const plan = await get('/demo')
const byName = new Map((await devices()).map((d) => [d.name, d]))
const named = (name) => byName.get(name) ?? fail(`no device ${name}`)
const fail = (text) => {
  throw new Error(text)
}
const act = async (name, action) => call('POST', `/demo/${named(name).host}`, action)
const check = (name) => call('POST', `/devices/${named(name).id}/check`)
const does = async (name, ...actions) => {
  for (const a of actions) await act(name, a)
  return check(name)
}
const versions = (name) => get(`/devices/${named(name).id}/versions`)
const idle = () => until('the jobs', async () => (await get('/jobs')).every((j) => j.finished_at))

/** Changes the program behind the back of the server, and waits until it has noticed. */
async function edit(name) {
  const before = (await versions(name)).length
  await act(name, 'edit_program')
  await until(`a version of ${name}`, async () => (await versions(name)).length > before)
  await idle()
}

const KEPT = [
  ...['Dolum PLC', 'Paletleme PLC', 'Film sarma PLC', 'Tartım PLC'],
  ...['Dolum akışları', 'Pres sayaç bilgisayarı', 'Pano fanı', 'Zigbee ağı'],
]
await until('the first backups', async () => {
  const n = await Promise.all(KEPT.map(versions))
  return n.every((v) => v.length)
})
await until('the first recipes', async () => (await get(`/devices/${named('Şurup paneli').id}/data`)).totals.recipes)
await idle()

chapter(12_900, 'people and a second copy')
for (const [username, name, role] of [
  ['bakim', 'Bakım Mühendisi', 'engineer'],
  ['vardiya', 'Vardiya Operatörü', 'operator'],
]) {
  const word = secret()
  await call('POST', '/users', { username, name, password: word, role })
  await call('POST', '/auth/login', { username, password: word }, { as: username })
}
const see = async (as) => {
  const open = (await get('/events?limit=200')).events.filter((e) => !e.acknowledged_at && e.severity !== 'info')
  await call(
    'POST',
    '/events/ack',
    open.map((e) => e.id),
    { as },
  )
}

chapter(8_700, 'the flows and the press counter are changed')
await edit('Dolum akışları')
await edit('Pres sayaç bilgisayarı')
const note = async (name, input) => call('PATCH', `/versions/${(await versions(name))[0].id}`, input, { as: 'bakim' })
await note('Dolum akışları', { note: 'Uyarı sınırı 0,1 bar yükseltildi', approved: true })

chapter(5_900, 'a fault at the labels')
await does('Etiketleme PLC', 'fault')
chapter(5_882, 'and its end')
await does('Etiketleme PLC', 'clear', 'run')
await see('vardiya')

async function store(name, file, text, note) {
  const form = new FormData()
  form.append('note', note)
  form.append('files', new Blob([text]), file)
  await call('POST', `/devices/${named(name).id}/versions`, form, { as: 'bakim' })
}
chapter(4_300, 'the project of the wrapper')
await store('Streç PLC', 'Wrapper.L5X', project(false), 'Devreye alma sonrası')

chapter(3_100, 'the filling PLC is changed')
await edit('Dolum PLC')
await note('Dolum PLC', { note: 'Dolum süresi ayarlandı', approved: true })

chapter(2_880, 'the wrapper stops without film')
await store('Streç PLC', 'Wrapper.L5X', project(true), 'Film bitince tabla durur')

chapter(1_810, 'the compressor is not reached')
await does('Kompresör PLC', 'disconnect')
chapter(1_797, 'and is back')
await does('Kompresör PLC', 'connect')
chapter(1_290, 'a servo of the box line')
await does('Koli PLC', 'fault')
chapter(1_262, 'is mended')
await does('Koli PLC', 'clear', 'run')
await see('vardiya')

chapter(620, 'backups of the night and the second copy')
for (const name of KEPT) await call('POST', `/devices/${named(name).id}/backup`, { note: '' })
await idle()
await call('POST', '/copies', {
  ...{ name: 'Yedek sunucu', kind: 'folder', path: second, username: '', password: null },
  ...{ images: true, screens: true, daily_at: 180, enabled: true },
})
await until('the second copy', async () => (await get('/copies'))[0]?.done_at, 180)
await idle()

chapter(410, 'somebody works at the panel')
await useScreen(PORT, cookies.get('bakim'), named('Dolum paneli').id, 'Hız ayarı')

chapter(330, 'a recipe is changed')
const panel = named('Şurup paneli').id
const recipes = async () => (await get(`/devices/${panel}/data/files?kind=recipe&offset=0&limit=200`)).files
const contents = (files) => files.reduce((n, f) => n + f.contents, 0)
async function editRecipe() {
  const before = contents(await recipes())
  await act('Şurup paneli', 'edit_recipe')
  await until('the recipe', async () => contents(await recipes()) > before)
  await idle()
}
await editRecipe()

chapter(131, 'water in the energy centre')
await does('Su sensörü', 'fault')
await until('water', async () => (await check('Su sensörü')).condition !== 'ok')
chapter(122, 'is wiped away')
await act('Su sensörü', 'clear')
await until('no water', async () => (await check('Su sensörü')).condition === 'ok')
await see('vardiya')

chapter(96, 'the film is changed')
await does('Film sarma PLC', 'stop')
chapter(91, 'and it goes on')
await does('Film sarma PLC', 'run')
chapter(48, 'a battery grows weak')
await does('Su arıtma PLC', 'fault')
await does('Su arıtma PLC', 'run')
chapter(14, 'the palletizer is changed')
await edit('Paletleme PLC')
await sleep(6000)

// --- What the interface asks for ---

const now = Date.now()
chapters.push({ at: now, ago: 0 })

/** The moment in the story, as if the recording had taken nine days. */
function told(at) {
  const i = chapters.findLastIndex((c) => c.at <= at)
  if (i < 0) return now - chapters[0].ago - (chapters[0].at - at)
  if (i === chapters.length - 1) return at
  const [from, next] = [now - chapters[i].ago, now - chapters[i + 1].ago]
  return Math.min(from + (at - chapters[i].at), next - 1)
}
const isTime = (n) => Number.isInteger(n) && n > now - 86_400_000 && n < now + 86_400_000
const each = (value, change) => {
  if (Array.isArray(value)) return value.map((v) => each(v, change))
  if (value && typeof value === 'object')
    return Object.fromEntries(Object.entries(value).map(([k, v]) => [change(k), each(v, change)]))
  return change(value)
}
const inStory = (value) => each(value, (v) => (typeof v === 'number' && isTime(v) ? told(v) : v))

/** Where another plant runs on this computer, the ports of this one are high. */
const USUAL = { 'siemens-web': 443, shelly: 80, 'schneider-ftp': 21, 'hmi-ftp': 21 }
const usual = (port, driver) => (port >= 49_152 && port !== 64_818 ? USUAL[driver] : port > 20_000 ? port - 20_000 : port)
const ports = new Map()
const learn = (host, port, driver) => port && ports.set(`${host}:${port}`, `${host}:${usual(port, driver)}`)

const mine = Object.values(networkInterfaces())
  .flat()
  .filter((a) => !a.internal)
  .map((a) => a.address)
const escaped = (path) => JSON.stringify(path).slice(1, -1)
const neutral = (value) => {
  let text = JSON.stringify(value)
  for (const [from, to] of [
    ...[data, second].map((path, i) => [escaped(path), escaped([NEUTRAL.data, NEUTRAL.second][i])]),
    ...mine.map((address) => [address, NEUTRAL.address]),
    ...ports,
  ])
    text = text.replaceAll(from, to)
  return JSON.parse(text)
}

const list = await devices()
const slim = {}
for (const path of [
  ...['state', 'areas', 'devices', 'placements', 'status', 'ways', 'backups', 'backups/policy', 'jobs', 'demo'],
  ...['bridges', 'watches', 'copies', 'update', 'screens/policy'],
])
  slim[path] = await get(`/${path}`)
slim.events = (await get('/events?limit=500')).events
const rest = {}
for (const path of ['drivers', 'formats', 'users', 'network', 'about', 'load/trust', 'cards', 'restore', 'audit/verify'])
  rest[path] = await get(`/${path}`)
rest.audit = await get('/audit?limit=500')
// The second copy lies on another computer in the story, and the disk of this one is not told.
for (const c of slim.copies) Object.assign(c, { same_disk: false, free: 3.1e12, total: 4e12 })
// Only the card of the virtual plant. The disks of this computer are nobody's business.
rest.cards.cards = rest.cards.cards.filter((c) => c.bus === 'virtual')
rest.looks = Object.fromEntries(
  await Promise.all(rest.cards.cards.map(async (c) => [c.number, await get(`/cards/${c.number}`)])),
)
rest.of = {}
for (const { id } of list) {
  const one = (path) => get(`/devices/${id}/${path}`)
  rest.of[id] = {
    ...{ screen: await one('screen'), data: await one('data'), running: await one('running') },
    ...{ copies: await one('copies'), images: await one('card-images') },
  }
}
for (const d of list) {
  learn(d.host, d.port, d.driver)
  if (d.program) learn(d.host, d.program.port, d.program.driver)
  const { data: files, screen } = rest.of[d.id]
  if (files.way) learn(d.host, files.way.port, files.way.driver)
  if (screen.settings.port) learn(d.host, screen.settings.port, 'vnc')
}
for (const d of [...slim.devices, ...slim.devices.flatMap((d) => d.program ?? [])]) d.port &&= usual(d.port, d.driver)
for (const { data: files, screen } of Object.values(rest.of)) {
  if (files.way) files.way.port &&= usual(files.way.port, files.way.driver)
  for (const part of [screen.settings, screen.check]) if (part) part.port &&= usual(part.port, 'vnc')
}

// --- One minute of the plant ---

console.log('one minute of measured values')
const pace = 1600
const heard = new Map(list.map((d) => [d.id, []]))
const live = new WebSocket(`ws://127.0.0.1:${PORT}/api/v1/live`, {
  headers: { cookie: cookies.get('demo'), origin: `http://127.0.0.1:${PORT}` },
})
live.onmessage = ({ data }) => {
  const m = JSON.parse(data)
  if (m.type === 'status') heard.get(m.data.device_id)?.push([m.data.latency_ms, ...m.data.metrics.map((x) => x.value)])
}
const io = {}
for (let i = 0; i < 40; i++) {
  const next = Date.now() + pace
  await Promise.all(
    list.map(async ({ id }) => {
      const { status, value } = await call('GET', `/devices/${id}/io`, undefined, { raw: true })
      if (status !== 200) {
        io[id] ??= { error: { status, ...value } }
        return
      }
      const { source, points } = value.report
      io[id] ??= { source, points: points.map(({ value: _, ...p }) => p), frames: [] }
      io[id].frames?.push(points.map((p) => p.value))
    }),
  )
  await sleep(Math.max(0, next - Date.now()))
}
live.close()
const series = Object.fromEntries(heard)

// --- What some buttons of the plant bring ---

const units = {}
/** Where the program cannot be read, OTCenter only says that it is another one. */
for (const { host, actions } of plan) {
  const there = list.filter((x) => x.host === host)
  if (!actions.includes('edit_program') || there.some((d) => KEPT.includes(d.name))) continue
  const [d] = there
  const isNews = (e) => e.device_id === d.id && e.kind.startsWith('program.') && e.at > since
  const since = Date.now()
  await call('POST', `/demo/${host}`, 'edit_program')
  const e = await until(`news of ${d.name}`, async () => (await get('/events?limit=20')).events.find(isNews))
  units[host] = { edited: { kind: e.kind, severity: e.severity, data: e.data } }
}
const seenScreen = (action) =>
  act('Dolum paneli', action).then(() => call('POST', `/devices/${named('Dolum paneli').id}/screen/check`))
const [off, on] = [await seenScreen('screen_off'), await seenScreen('screen_on')]
for (const c of [off, on]) c.port = 5900
// The panel of another demo plant on this computer may have answered in its place.
if (off.finding === 'other_port') off.finding = 'off'
units.screen = { off, on }
await act('Dolum PLC', 'protect')
const refused = await call('POST', `/devices/${named('Dolum PLC').id}/backup`, { note: '' })
await idle()
const { error_kind, error_text } = (await get('/jobs')).find((j) => j.id === refused.id)
units.protected = { error_kind, error_text }
await act('Dolum PLC', 'unprotect')

// --- Programs, with three more changes in stock ---

const recordedOf = new Map()
for (const d of list) recordedOf.set(d.name, await versions(d.name))
/** Parts of the versions, once each. */
async function programOf(name) {
  const told = recordedOf.get(name)
  const all = await versions(name)
  const isStock = (v) => !told.some((t) => t.id === v.id)
  const book = { versions: told, stock: all.filter(isStock).reverse(), details: {}, parts: [], compared: {}, texts: {} }
  const known = new Map()
  const keep = (view) => {
    const isPlain = view.type === 'lines' && !view.truncated && view.rows.every((r) => r.kind === 'same')
    const part = isPlain ? view.rows.map((r) => r.text).join('\n') : view
    const key = JSON.stringify(part)
    if (!known.has(key)) known.set(key, book.parts.push(part) - 1)
    return known.get(key)
  }
  const text = (id, file, path, more) => get(`/versions/${id}/text?${new URLSearchParams({ file, path, ...more })}`)
  for (const v of all) {
    const { files, texts } = await get(`/versions/${v.id}`)
    const kept = []
    for (const t of texts) kept.push({ ...t, part: keep(await text(v.id, t.file, t.path, { full: true })) })
    book.details[v.id] = { files, texts: kept }
  }
  for (const v of all)
    for (const older of all) {
      const comes = v.number > older.number || (isStock(v) && isStock(older))
      if (v === older || !comes || v.stream !== older.stream) continue
      const files = await get(`/versions/${v.id}/compare/${older.id}`)
      const pair = `${v.id}/${older.id}`
      book.compared[pair] = files
      for (const f of files)
        for (const t of f.texts)
          book.texts[`${pair}/${f.path}/${t.path}`] = keep(await text(v.id, f.path, t.path, { older: older.id, full: false }))
    }
  return book
}
console.log('programs')
for (let i = 0; i < 3; i++) for (const name of KEPT) await edit(name)
rmSync(out, { recursive: true, force: true })
mkdirSync(join(out, 'programs'), { recursive: true })
const programs = {}
for (const d of list) {
  if (!recordedOf.get(d.name).length) continue
  const file = d.asset_tag.toLowerCase() || basename(d.id)
  programs[d.id] = file
  write(`programs/${file}`, await programOf(d.name))
}

console.log('recipes')
const files = {}
for (const kind of ['recipe', 'log'])
  files[kind] = (await get(`/devices/${panel}/data/files?kind=${kind}&offset=0&limit=200`)).files
const recorded = structuredClone(files)
await editRecipe()
await editRecipe()
const book = { files: recorded, details: {}, stock: [], texts: {}, pairs: {} }
for (const f of [...(await recipes()), ...files.log]) {
  const { contents } = await get(`/data-files/${f.id}`)
  const known = recorded[f.kind].find((r) => r.id === f.id).contents
  book.stock.push(...contents.slice(0, contents.length - known).map((c) => ({ file: f.id, content: c })).reverse())
  book.details[f.id] = contents.slice(contents.length - known)
  for (const c of contents) book.texts[c.id] = await get(`/data-contents/${c.id}/text?full=true`)
  for (const c of contents)
    for (const older of contents)
      if (c !== older) book.pairs[`${c.id}/${older.id}`] = await get(`/data-contents/${c.id}/text?full=true&older=${older.id}`)
}

// --- The library ---

const library = await get('/library')
const makers = new Map()
for (const file of readdirSync(join(root, 'library')).filter((f) => f.endsWith('.json')).sort()) {
  const part = JSON.parse(readFileSync(join(root, 'library', file), 'utf8'))
  const known = makers.get(part.vendor.id)
  if (known) known.families.push(...part.families)
  else makers.set(part.vendor.id, part)
}
/** The server reads the last digit of a few lengths differently. */
const comparable = ({ vendors }) => {
  const sorted = vendors.toSorted((a, b) => a.vendor.id.localeCompare(b.vendor.id))
  return each(sorted, (v) => (typeof v === 'number' ? Math.round(v * 1e6) / 1e6 : v))
}
const made = asServed([...makers.values()], rest.drivers.map((d) => d.id))
if (!isDeepStrictEqual(comparable(made), comparable(library)))
  fail('src/demo/served.ts makes another library than the server')
const used = new Set(list.map((d) => d.model_id))
const few = library.vendors
  .map((v) => ({ ...v, families: v.families.map((f) => ({ ...f, models: f.models.filter((m) => used.has(m.id)) })) }))
  .map((v) => ({ ...v, families: v.families.filter((f) => f.models.length) }))
  .filter((v) => v.families.length)

// --- The files ---

/** An alarm lasted as long as the story says, not as long as the recording. */
function lasting(events) {
  const begins = { 'device.online': 'device.offline', 'device.recovered': 'device.fault', 'device.cleared': 'device.warning' }
  for (const e of events) {
    const begin = begins[e.kind]
    const since = begin && events.find((b) => b.kind === begin && b.device_id === e.device_id && b.id < e.id)
    if (since) e.data.after_ms = e.at - since.at
  }
  return events
}
function write(name, value) {
  const text = JSON.stringify(neutral(name.startsWith('programs') ? inStory(value) : value))
  for (const word of secrets()) if (text.includes(word)) fail(`${name}: still holds "${word}"`)
  writeFileSync(join(out, `${name}.json`), text)
  console.log(`${name}: ${kb(text.length)} KB, ${kb(gzipSync(text).length)} KB packed`)
}
function kb(n) {
  return (n / 1024).toFixed(1)
}
function secrets() {
  const [home, temp] = [homedir(), tmpdir()].flatMap((p) => escaped(p))
  const disks = ['VMware', 'NTFS']
  return [userInfo().username, hostname(), home, temp, escaped(folder), escaped(root), ...mine, ...disks]
}

const base = inStory(slim)
lasting(base.events)
write('base', { at: now, programs, series, ...base })
write('rest', inStory(rest))
write('io', { pace, of: io })
write('recipes', inStory(book))
write('library', { ...library, vendors: few })

// --- What the buttons of the plant do ---

console.log('the buttons')
const health = ({ condition, mode, error_kind, error_text, diagnostics, metrics }) => ({
  ...{ condition, mode, error_kind, error_text, diagnostics, metrics },
})
const face = (s) => JSON.stringify(s.map((h) => [h.condition, h.mode, h.diagnostics.map((d) => d.code)]))
const HEARD_LATE = ['127.77.0.41', '127.77.0.42', '127.77.0.45']
async function learnButtons({ host, actions }) {
  console.log(`  ${host}`)
  const ids = list.filter((d) => d.host === host).map((d) => d.id)
  const look = async () => {
    await sleep(HEARD_LATE.includes(host) ? 3500 : 50)
    const states = []
    for (const id of ids) states.push(health(await call('POST', `/devices/${id}/check`)))
    return states
  }
  const press = (action) => call('POST', `/demo/${host}`, action)
  // A fault leaves its mark on some devices, so it comes last.
  const moves = ['run', 'clear', 'stop', 'fault'].filter((a) => actions.includes(a))
  const begin = face(await look())
  for (const a of ['clear', 'run']) if (moves.includes(a)) await press(a)
  const looks = [{ states: await look(), to: {}, way: [] }]
  for (let i = 0; i < looks.length; i++) {
    for (const action of moves) {
      // Back to the beginning, and the way that led here.
      for (const a of ['clear', 'run']) if (moves.includes(a)) await press(a)
      if (i) for (const a of looks[i].way) await press(a)
      await press(action)
      const states = await look()
      let to = looks.findIndex((l) => face(l.states) === face(states))
      if (to < 0) to = looks.push({ states, to: {}, way: [...looks[i].way, action] }) - 1
      looks[i].to[action] = to
    }
  }
  for (const a of ['clear', 'run']) if (moves.includes(a)) await press(a)
  const start = looks.findIndex((l) => face(l.states) === begin)
  if (start < 0) fail(`${host} did not come back to how it was`)
  units[host] = { ...units[host], ids, start, looks: looks.map(({ states, to }) => ({ states, to })) }
  if (actions.includes('disconnect')) {
    await press('disconnect')
    units[host].away = await look()
    const lost = (await get('/events?limit=100')).events.find((e) => e.kind === 'way.lost')
    if (lost && HEARD_LATE.includes(host)) Object.assign(units[host], { way: lost.data, ways: await get('/ways') })
    await press('connect')
    await until(`${host} to come back`, async () => {
      const states = await look()
      if (states.every((s) => s.condition !== 'offline' && s.condition !== 'unknown')) return true
      console.log(`    ${face(states)}`)
    })
  }
}
// Those that share the alarm of a broker one after the other, the rest in three rows.
const isLate = ({ host }) => HEARD_LATE.includes(host)
const others = plan.filter((d) => !isLate(d))
const rows = [plan.filter(isLate), ...[0, 1, 2].map((row) => others.filter((_, i) => i % 3 === row))]
await Promise.all(
  rows.map(async (row) => {
    for (const d of row) await learnButtons(d)
  }),
)
write('units', units)
process.exit()
