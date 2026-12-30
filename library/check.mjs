// Checks library files against the rules in README.md: node library/check.mjs [file ...]
import { readdirSync, readFileSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const files = process.argv.slice(2).length
  ? process.argv.slice(2)
  : readdirSync(here).filter((f) => f.endsWith('.json')).map((f) => join(here, f))

const oneOf = {
  class: ['plc', 'safety_plc', 'motion', 'smart_relay', 'hmi', 'ipc', 'gateway', 'remote_io', 'microcontroller', 'sensor',
    'single_board'],
  pin: ['signal', 'power', 'ground', 'control', 'unused'],
  caution: ['boot', 'input_only', 'reserved'],
  lifecycle: ['active', 'legacy', 'discontinued', 'unknown'],
  function: ['identify', 'health', 'io', 'fingerprint', 'program_read', 'program_write', 'image', 'screen'],
  access: ['automatic', 'bridge', 'assisted', 'none'],
  evidence: ['unverified', 'documented', 'simulated', 'field_verified'],
  method: ['vnc', 'web', 'vendor_tool', 'none'],
  driver: ['s7', 'siemens-web', 'slmp', 'fins', 'cip', 'umas', 'modbus', 'fatek', 'xgt', 'ping', 'tcp', 'otc-node',
    'tasmota-mqtt', 'tasmota', 'esphome', 'shelly', 'raspberry', 'node-red', 'schneider-m2x1', 'schneider-m221',
    'delta-dvp', 'weintek', 'fatek-fbs',
    'schneider-ftp', 'omron-ftp', 'hmi-ftp', 'zigbee2mqtt', 'zigbee-device'],
  place: ['panel', 'project', 'computer'],
  port: ['ethernet', 'fiber', 'rs232', 'rs485', 'rs422', 'usb_a', 'usb_b', 'usb_mini', 'usb_micro', 'usb_c', 'sd',
    'micro_sd', 'cf', 'can', 'profibus', 'mpi', 'expansion', 'audio', 'hdmi'],
}
const keys = {
  file: ['vendor', 'families'],
  vendor: ['id', 'name', 'name_en', 'country', 'former_names'],
  family: ['id', 'name', 'name_en', 'class', 'lifecycle', 'summary', 'tools', 'languages', 'protocols', 'driver', 'driver_options',
    'other_drivers', 'capabilities', 'project_files', 'screen', 'sources', 'models'],
  other_driver: ['driver', 'driver_options', 'when'],
  screen: ['method', 'port', 'max_clients', 'evidence', 'setup', 'password', 'licence', 'note'],
  setup: ['place', 'title', 'steps', 'evidence', 'source'],
  model: ['id', 'name', 'name_en', 'order_code', 'size', 'screen', 'ports', 'digital_inputs', 'digital_outputs', 'supply', 'chip',
    'memory', 'radio', 'pins', 'io', 'failsafe', 'drawing', 'note'],
  io: ['start', 'count'],
  pin: ['number', 'name', 'kind', 'address', 'functions', 'caution', 'x', 'y'],
}

const problems = []
const seen = new Map()
let families = 0
let models = 0
let confirmed = 0

for (const file of files) {
  const at = (where, what) => problems.push(`${file}: ${where}: ${what}`)
  let data
  try {
    data = JSON.parse(readFileSync(file, 'utf8'))
  } catch (e) {
    at('json', e.message)
    continue
  }
  const known = (obj, list, where) => Object.keys(obj).filter((k) => !list.includes(k)).forEach((k) => at(where, `unknown field "${k}"`))
  const pick = (v, list, where) => oneOf[list].includes(v) || at(where, `"${v}" is not a valid ${list}`)
  const text = (t, where, needed) => {
    if (!t) return needed && at(where, 'text is missing')
    if (typeof t.tr !== 'string' || typeof t.en !== 'string') return at(where, 'needs "tr" and "en"')
    if (needed && (!t.tr || !t.en)) at(where, 'text is empty')
    if (!t.tr !== !t.en) at(where, 'only one language is filled')
  }
  const id = (v, parent, where) => {
    if (!/^[a-z0-9]+(-[a-z0-9]+)*(\.[a-z0-9]+(-[a-z0-9]+)*)*$/.test(v ?? '')) at(where, `bad id "${v}"`)
    if (parent && !v?.startsWith(`${parent}.`)) at(where, `id must start with "${parent}."`)
    if (parent && v?.split('.').length !== parent.split('.').length + 1) at(where, `id "${v}" has the wrong depth`)
    if (parent && seen.has(v)) at(where, `duplicate id, also in ${seen.get(v)}`)
    if (parent) seen.set(v, file)
  }
  /** Most names are types and the same everywhere. One with Turkish letters or words needs an English one too. */
  const naming = ({ name, name_en }, where) => {
    if (!name) at(where, 'name is missing')
    const turkish = (s) => /[çğıöşüÇĞİÖŞÜ]|\b(nesil|kompakt|ekran|tek|kutu|genel)\b/i.test(s ?? '')
    if ((turkish(name) || data.vendor.id === 'generic') && !name_en) at(where, `"${name}" needs "name_en"`)
    if (name_en != null && (!name_en || name_en === name || turkish(name_en))) at(where, `bad name_en "${name_en}"`)
  }
  const num = (v, min, max, where) => (typeof v === 'number' && v >= min && v <= max) || at(where, `${v} is out of range`)

  known(data, keys.file, 'file')
  known(data.vendor, keys.vendor, 'vendor')
  id(data.vendor.id, null, 'vendor')
  naming(data.vendor, 'vendor')
  text(data.vendor.country, 'vendor.country', true)
  // Stand-ins for devices that are not in the library claim nothing and need no source.
  const generic = data.vendor.id === 'generic'
  for (const f of data.families) {
    families++
    const w = f.id
    known(f, keys.family, w)
    id(f.id, data.vendor.id, w)
    naming(f, w)
    pick(f.class, 'class', w)
    pick(f.lifecycle, 'lifecycle', w)
    text(f.summary, `${w}.summary`, true)
    if (f.driver) pick(f.driver, 'driver', w)
    for (const [k, v] of Object.entries(f.driver_options ?? {})) typeof v === 'string' || at(w, `driver option ${k} must be text`)
    for (const o of f.other_drivers ?? []) {
      known(o, keys.other_driver, `${w}.other_drivers`)
      pick(o.driver, 'driver', w)
      if (o.driver === f.driver) at(w, `"${o.driver}" is already the first driver`)
      text(o.when, `${w}.other_drivers`, true)
      for (const [k, v] of Object.entries(o.driver_options ?? {})) typeof v === 'string' || at(w, `driver option ${k} must be text`)
    }
    for (const list of ['tools', 'languages', 'protocols', 'capabilities', 'models']) Array.isArray(f[list]) || at(w, `${list} must be a list`)
    for (const p of f.protocols ?? []) {
      if (p.port != null) num(p.port, 1, 65535, `${w}.protocols`)
      text(p.note, `${w}.protocols.${p.name}`)
    }
    const functions = (f.capabilities ?? []).map((c) => c.function)
    if (new Set(functions).size !== functions.length) at(w, 'a function is listed twice')
    if (!generic) for (const fn of oneOf.function) fn === 'io' || functions.includes(fn) || at(w, `capability "${fn}" is missing`)
    for (const c of f.capabilities ?? []) {
      pick(c.function, 'function', w)
      pick(c.access, 'access', w)
      if (!['unverified', 'documented'].includes(c.evidence)) at(w, `evidence "${c.evidence}" is not allowed in the library`)
      text(c.note, `${w}.${c.function}`)
    }
    if (f.screen) {
      pick(f.screen.method, 'method', w)
      pick(f.screen.evidence, 'evidence', w)
      known(f.screen, keys.screen, `${w}.screen`)
      for (const t of ['note', 'password', 'licence']) text(f.screen[t], `${w}.screen.${t}`)
      for (const s of f.screen.setup ?? []) {
        const at_ = `${w}.screen.setup`
        known(s, keys.setup, at_)
        pick(s.place, 'place', at_)
        text(s.title, at_, true)
        s.steps?.length || at(at_, 'no steps')
        for (const step of s.steps ?? []) text(step, at_, true)
        if (!['unverified', 'documented'].includes(s.evidence)) at(at_, `evidence "${s.evidence}" is not allowed`)
        ;/^https?:\/\//.test(s.source ?? '') || (generic && !s.source) || at(at_, `bad source "${s.source}"`)
      }
    }
    if (!generic && !f.sources?.length) at(w, 'no source')
    for (const s of f.sources ?? []) /^https?:\/\//.test(s.url) || at(w, `bad source url "${s.url}"`)
    for (const e of f.project_files ?? []) /^[a-z0-9*]+$/i.test(e) || at(w, `bad extension "${e}"`)
    if (!f.models?.length) at(w, 'no models')
    for (const m of f.models ?? []) {
      models++
      known(m, keys.model, m.id)
      id(m.id, f.id, m.id)
      naming(m, m.id)
      num(m.size?.width, 10, 900, `${m.id}.size.width`)
      num(m.size?.height, 10, 700, `${m.id}.size.height`)
      if (typeof m.size?.confirmed !== 'boolean') at(m.id, 'size.confirmed is missing')
      if (m.size?.confirmed) confirmed++
      if (m.screen) num(m.screen.inches, 0.5, 30, `${m.id}.screen`)
      if (['hmi'].includes(f.class) && !m.screen) at(m.id, 'a panel needs a screen')
      for (const p of m.ports ?? []) {
        pick(p.kind, 'port', m.id)
        num(p.count, 1, 16, `${m.id}.ports`)
      }
      for (const r of m.io ?? []) {
        known(r, keys.io, `${m.id}.io`)
        if (!/^%?[A-Z]+[0-9]/.test(r.start ?? '')) at(m.id, `"${r.start}" is not an address`)
        num(r.count, 1, 1024, `${m.id}.io.count`)
      }
      for (const row of m.pins ?? []) {
        const w = `${m.id}.pins.${row.id}`
        row.pins?.length || at(w, 'no pins')
        const numbers = (row.pins ?? []).map((p) => p.number)
        if (new Set(numbers).size !== numbers.length) at(w, 'a pin number is there twice')
        for (const p of row.pins ?? []) {
          known(p, keys.pin, w)
          pick(p.kind, 'pin', w)
          if (p.caution) pick(p.caution, 'caution', w)
          if (!p.name) at(w, `pin ${p.number} has no name`)
          if (p.address && p.kind !== 'signal') at(w, `pin ${p.number} has an address but is ${p.kind}`)
          if ((p.x == null) !== (p.y == null)) at(w, `pin ${p.number} has only one coordinate`)
        }
      }
      if (m.drawing?.template !== f.id.replaceAll('.', '-')) at(m.id, `template must be "${f.id.replaceAll('.', '-')}"`)
      text(m.note, `${m.id}.note`)
      // The program refuses to write to these, so the mark may not be missing or be left behind.
      const named = data.vendor.id === 'siemens' && f.class === 'plc' && /^CPU (\d+(SP )?H?T?F|4\d\d-\dH)/.test(m.name)
      const told = /safety program/i.test(m.note?.en ?? '')
      if ('failsafe' in m && m.failsafe !== true) at(m.id, 'failsafe is true or left out')
      if (!m.failsafe && (named || (told && f.class !== 'safety_plc'))) at(m.id, 'a fail-safe controller needs "failsafe": true')
      if (m.failsafe && !told) at(m.id, 'the note has to say that the safety program is not written')
    }
  }
}

console.log(`${files.length} files, ${families} families, ${models} models, ${confirmed} sizes confirmed`)
if (problems.length) {
  console.log(`${problems.length} problems:\n${problems.slice(0, 60).join('\n')}`)
  process.exit(1)
}
