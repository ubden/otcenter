// Checks the files of this folder: node technical/check.mjs [vendor file ...]
// Lists what our front drawing of a model has: node technical/check.mjs --parts <model id> ...
import { existsSync, readdirSync, readFileSync } from 'node:fs'
import { dirname, isAbsolute, join } from 'node:path'
import { fileURLToPath } from 'node:url'
import { isPart, isRow, matches, rowsOf, setsOf, technicalOf } from '../web/src/technical/resolve.ts'
import { FACES, KINDS, ROLES, SOCKETS, TURNS, VALUES } from '../web/src/technical/types.ts'
import { drawFace, drawParts, SHOWCASE } from '../web/src/drawings/index.ts'

/** Words of a lamp. A sign with one of them is a sentence, not a name or a text that a display shows. */
const SAID = /, (off|on|lit|flash|blink|red|green|yellow|orange|amber)|\b(flash(es|ing)?|blinks?|blinking|lamps?)\b| (off|red|green|yellow|orange|amber)$/

const here = dirname(fileURLToPath(import.meta.url))
const read = (file) => JSON.parse(readFileSync(file, 'utf8'))
const library = join(here, '..', 'library')

const models = new Map()
const families = new Map()
for (const f of readdirSync(library).filter((f) => f.endsWith('.json'))) {
  const data = read(join(library, f))
  for (const family of data.families)
    for (const m of family.models) {
      models.set(m.id, { ports: [], pins: [], io: [], screen: null, note: { tr: '', en: '' }, ...m, drawing: { params: {}, ...m.drawing } })
      families.set(m.id, family)
    }
}

/** Parts of a front that are no connections. */
const LOOKS = ['lamp', 'screen', 'display', 'pin']
/** Parts that a connection may name but need not. */
const EXTRA = ['button', 'switch', 'battery', 'connector']
/** The parts of the front by kind, each with the number of its contacts. */
function parts(model) {
  const out = {}
  const art = drawFace(model, 'front', [])
  const starts = [...art.matchAll(/<g data-part="(\w+)"/g)]
  for (const [i, m] of starts.entries()) {
    if (LOOKS.includes(m[1])) continue
    const piece = art.slice(m.index, starts[i + 1]?.index)
    ;(out[m[1]] ??= []).push((piece.match(/data-contact="/g) ?? []).length)
  }
  return out
}

const args = process.argv.slice(2)
if (args[0] === '--parts') {
  for (const pattern of args.slice(1))
    for (const m of models.values())
      if (matches(pattern, m.id))
        console.log(m.id, `${m.size.width}x${m.size.height}x${m.size.depth ?? '?'} mm`, JSON.stringify(parts(m)), 'lamps', [...drawParts(m, SHOWCASE).matchAll(/data-part="lamp" data-name="([^"]*)"/g)].map((x) => x[1]).join(' '), 'ports', JSON.stringify(m.ports), 'supply', m.supply, 'DI/DO', m.digital_inputs, m.digital_outputs)
  process.exit()
}

const problems = []
const files = args.length
  ? args.map((a) => (a.endsWith('.json') ? a : `${a}.json`)).map((a) => (isAbsolute(a) ? a : join(here, a)))
  : readdirSync(here).filter((f) => f.endsWith('.json') && f !== 'standard.json').map((f) => join(here, f))
// A file that is still being written elsewhere may have its own one beside it.
const standardFile = [...files.map((f) => join(dirname(f), 'standard.json')), join(here, 'standard.json')].find(existsSync) ?? ''
const standard = standardFile ? read(standardFile) : { sources: {}, kinds: {}, pinouts: {} }
if (!args.length || args.some((a) => a.includes('standard'))) checkStandard()

let connections = 0
let contacts = 0
let silent = 0
const covered = new Set()
const powered = new Set()
const told = new Set()
const explained = new Set()
for (const file of files) if (!file.endsWith('standard.json')) check(file)

/** The sign of a fault for a message: words are in both languages. */
function signOf(f) {
  return f.sign?.en ?? f.sign
}

function helpers(name, sources) {
  const at = (where, what) => problems.push(`${name}: ${where}: ${what}`)
  const known = (o, list, where) => Object.keys(o).filter((k) => !list.includes(k)).forEach((k) => at(where, `unknown field "${k}"`))
  const text = (t, where, most = 420) => {
    if (!t || typeof t.tr !== 'string' || typeof t.en !== 'string' || !t.tr.trim() || !t.en.trim()) return at(where, 'needs "tr" and "en"')
    known(t, ['tr', 'en'], where)
    if (/[—]/.test(t.tr + t.en)) at(where, 'no long dashes')
    if (t.tr.length > most || t.en.length > most) at(where, `longer than ${most} letters`)
  }
  const terms = (all, where) => {
    for (const [k, v] of Object.entries(all ?? {})) {
      const w = `${where}.terms["${k}"]`
      known(v, ['signal', 'role', 'level', 'what', 'tip'], w)
      if (!ROLES.includes(v.role)) at(w, `"${v.role}" is not a role`)
      text(v.what, `${w}.what`)
      if (v.level) text(v.level, `${w}.level`)
      if (v.tip) text(v.tip, `${w}.tip`)
      if (k.indexOf('*') >= 0 && k.indexOf('*') !== k.length - 1) at(w, '* may stand at the end only')
    }
  }
  const refs = (list, where, needed) => {
    if (needed && !list?.length) at(where, 'no source')
    for (const r of list ?? []) {
      known(r, ['of', 'where'], `${where}.sources`)
      if (!sources[r.of]) at(where, `source "${r.of}" is not in the list`)
      if (!r.where) at(where, `source "${r.of}" without its place ("where")`)
    }
  }
  const list = () => {
    for (const [k, s] of Object.entries(sources)) {
      known(s, ['title', 'url'], `sources.${k}`)
      if (!s.title) at(`sources.${k}`, 'no title')
      if (!/^https?:\/\//.test(s.url ?? '')) at(`sources.${k}`, `bad address "${s.url}"`)
    }
  }
  return { at, known, text, terms, refs, list }
}

function checkStandard() {
  const { at, text, terms, refs, list } = helpers('standard.json', standard.sources)
  list()
  for (const [k, v] of Object.entries(standard.kinds)) {
    if (!KINDS.includes(k)) at(`kinds.${k}`, 'is no kind')
    text(v.purpose, `kinds.${k}.purpose`)
    if (v.level) text(v.level, `kinds.${k}.level`)
    for (const { for: where, boards, ...t } of v.tips ?? []) {
      text(t, `kinds.${k}.tips`)
      if (where !== undefined) new RegExp(where)
      if (boards !== undefined && typeof boards !== 'boolean') at(`kinds.${k}.tips`, '"boards" is true, false or left out')
    }
    refs(v.sources, `kinds.${k}`)
  }
  for (const [k, v] of Object.entries(standard.pinouts)) {
    const [is, socket] = k.split('/')
    if (!KINDS.includes(is) || !SOCKETS.includes(socket)) at(`pinouts.${k}`, 'must be kind/socket')
    terms(v.terms, `pinouts.${k}`)
    refs(v.sources, `pinouts.${k}`, true)
    for (const name of v.rows.flat()) if (!v.terms[name]) at(`pinouts.${k}`, `contact "${name}" is not explained`)
  }
}

function check(path) {
  const name = path.split(/[\\/]/).at(-1)
  const data = read(path)
  const { at, known, text, terms, refs, list } = helpers(name, data.sources)
  known(data, ['vendor', 'sources', 'sets'], 'file')
  list()
  const used = new Set()
  for (const [i, s] of data.sets.entries()) {
    const w = `sets[${i}]`
    known(s, ['models', 'terms', 'connections', 'tips', 'about', 'values', 'faults', 'sources'], w)
    if (s.about) text(s.about, `${w}.about`, 700)
    for (const [k, v] of Object.entries(s.values ?? {})) VALUES.includes(k) ? text(v, `${w}.values.${k}`) : at(w, `"${k}" is no value`)
    for (const f of s.faults ?? []) {
      const fw = `${w}.faults["${signOf(f)}"]`
      known(f, ['sign', 'lamp', 'meaning', 'remedy', 'sources'], fw)
      if (!f.sign) at(fw, 'sign is missing')
      else if (typeof f.sign !== 'string') text(f.sign, `${fw}.sign`, 120)
      else if (SAID.test(f.sign)) at(fw, 'the sign has words, so it is needed in both languages')
      text(f.meaning, `${fw}.meaning`)
      if (f.remedy) text(f.remedy, `${fw}.remedy`)
      refs(f.sources, fw)
    }
    for (const m of s.models) {
      const hit = [...models.keys()].filter((id) => matches(m, id))
      if (!hit.length) at(w, `"${m}" names no model`)
      if (hit.some((id) => !id.startsWith(`${data.vendor}.`))) at(w, `"${m}" is not of ${data.vendor}`)
      hit.forEach((id) => used.add(id))
    }
    terms(s.terms, w)
    refs(s.sources, w, true)
    for (const t of s.tips ?? []) text(t, `${w}.tips`)
    for (const c of s.connections ?? []) {
      const cw = `${w}.${c.id}`
      known(c, ['id', 'label', 'is', 'socket', 'face', 'at', 'placed', 'turned', 'row', 'pitch', 'covered', 'optional', 'type', 'purpose', 'level', 'rows', 'terms', 'tips', 'cable', 'switched', 'sources'], cw)
      if (c.cable) text(c.cable, `${cw}.cable`)
      if ('switched' in c && typeof c.switched !== 'boolean') at(cw, 'switched is true or false')
      if ('switched' in c && c.is !== 'ethernet') at(cw, 'only Ethernet is switched')
      if (!/^[a-z0-9]+(-[a-z0-9]+)*$/.test(c.id ?? '')) at(cw, `bad id "${c.id}"`)
      if (typeof c.label !== 'string') at(cw, 'label is missing')
      if (!KINDS.includes(c.is)) at(cw, `"${c.is}" is no kind`)
      if (!SOCKETS.includes(c.socket)) at(cw, `"${c.socket}" is no socket`)
      if (!FACES.includes(c.face)) at(cw, `"${c.face}" is no face`)
      if (c.face === 'front' && !c.at) at(cw, 'on the front it needs "at"')
      for (const k of ['placed', 'covered', 'optional']) if (k in c && c[k] !== true) at(cw, `${k} is true or left out`)
      if ('turned' in c && !TURNS.includes(c.turned)) at(cw, `turned is ${TURNS.map((x) => JSON.stringify(x)).join(', ')} or left out`)
      if ('row' in c && !(c.row?.length && rowsOf(c).every((r) => r && typeof r === 'string'))) at(cw, 'row is the id of a row of the library, or a list of them')
      if ('type' in c && (typeof c.type !== 'string' || !c.type)) at(cw, 'type is a name or left out')
      text(c.purpose, `${cw}.purpose`)
      if (c.level) text(c.level, `${cw}.level`)
      for (const t of c.tips ?? []) text(t, `${cw}.tips`)
      if (c.rows && (!Array.isArray(c.rows) || c.rows.some((r) => !Array.isArray(r) || !r.length || r.some((x) => typeof x !== 'string' || !x)))) at(cw, 'rows are lists of printed names')
      if (c.socket === 'terminals' && !c.rows) at(cw, 'terminals need "rows"')
      // The drawing counts the contacts of a D-sub by number, whichever side they are seen from.
      const pins = /^(db\d|vga)/.test(c.socket) && Array.isArray(c.rows) ? c.rows.flat().map(Number) : []
      if (pins.some((x, i) => x !== i + 1)) at(cw, 'the rows of a D-sub go by number: 1 2 3 4 5, 6 7 8 9')
      terms(c.terms, cw)
      refs(c.sources, cw)
    }
  }
  for (const id of used) {
    const model = models.get(id)
    const whole = technicalOf(model, [data], standard)
    const all = whole.connections.filter((c) => !isRow(c))
    const lamps = new Set([...drawParts(model, SHOWCASE).matchAll(/data-part="lamp" data-name="([^"]*)"/g)].map((m) => m[1]))
    for (const f of whole.faults) if (f.lamp && !lamps.has(f.lamp)) at(id, `fault "${signOf(f)}": our front has no lamp "${f.lamp}" (${[...lamps].join(', ')})`)
    if (whole.values.supply) powered.add(id)
    if (whole.faults.length) told.add(id)
    if (whole.about) explained.add(id)
    const ids = all.map((c) => c.id)
    const twice = ids.find((x, i) => ids.indexOf(x) !== i)
    if (twice) at(id, `connection "${twice}" is there twice`)
    const types = new Set(all.flatMap((c) => c.type ?? []))
    if (types.size === 1) at(id, `only one type, "${[...types][0]}"; a type needs another one beside it`)
    if (setsOf(id, data).some((s) => s.connections?.length)) covered.add(id)
    else continue
    for (const kind of new Set([...model.ports.map((p) => p.kind), ...all.map((c) => c.is)])) {
      if (KINDS.indexOf(kind) >= KINDS.indexOf('power') || kind === 'expansion') continue
      const want = model.ports.filter((p) => p.kind === kind).reduce((n, p) => n + p.count, 0)
      const have = all.filter((c) => c.is === kind && !c.optional).length
      if (want !== have) at(id, `library has ${want} × ${kind}, here are ${have}`)
    }
    const drawn = parts(model)
    const taken = new Set()
    for (const c of all) {
      connections++
      for (const r of rowsOf(c)) if (!model.pins.some((x) => x.id === r)) at(id, `${c.id}: the library has no row "${r}" (${model.pins.map((x) => x.id).join(', ')})`)
      for (const x of c.rows.flat()) x.known ? contacts++ : (silent++, c.socket === 'terminals' && at(id, `${c.id}: nothing explains "${x.name}"`))
      if (isPart(c.at)) {
        const key = `${c.at.part}:${c.at.index}`
        const n = drawn[c.at.part]?.[c.at.index]
        if (c.face !== 'front') at(id, `${c.id}: parts are on the front only`)
        else if (n === undefined) at(id, `${c.id}: our front has no ${key} (${JSON.stringify(drawn)})`)
        else if (n && c.rows.flat().length && n !== c.rows.flat().length) at(id, `${c.id}: ${c.rows.flat().length} contacts, the drawing has ${n}`)
        if (taken.has(key)) at(id, `${c.id}: ${key} is taken`)
        taken.add(key)
      } else if (c.at && 'x' in c.at) {
        const { width: w, height: h, depth: d } = model.size
        const [fw, fh] = c.face === 'front' || c.face === 'back' ? [w, h] : c.face === 'top' || c.face === 'bottom' ? [w, d ?? 70] : [d ?? 70, h]
        if (c.at.x < 0 || c.at.y < 0 || c.at.x > fw || c.at.y > fh) at(id, `${c.id}: ${c.at.x}, ${c.at.y} is outside ${fw} × ${fh} mm`)
      }
    }
    // Entries that share a row must have all its contacts between them, or the page would lose some.
    for (const key of new Set(all.filter((c) => c.row).map((c) => rowsOf(c).join(' + ')))) {
      const those = all.filter((c) => c.row && rowsOf(c).join(' + ') === key)
      const want = model.pins.filter((r) => rowsOf(those[0]).includes(r.id)).flatMap((r) => r.pins.map((p) => p.name))
      const have = those.flatMap((c) => c.rows.flat().map((x) => x.name))
      if (want.length && want.toSorted().join() !== have.toSorted().join()) at(id, `${those.map((c) => c.id).join(', ')}: other contacts than "${key}" of the library: ${want.join(' ')}`)
    }
    const named = all.flatMap((c) => [...new Set(rowsOf(c))].map((r) => [r, rowsOf(c).join(' + ')]))
    for (const r of new Set(named.map(([r]) => r))) if (new Set(named.filter(([x]) => x === r).map(([, key]) => key)).size > 1) at(id, `row "${r}" stands alone and in a list`)
    for (const [part, list] of Object.entries(drawn).filter(([part]) => !EXTRA.includes(part)))
      for (const i of list.keys()) if (!taken.has(`${part}:${i}`)) at(id, `our front has ${part}:${i}, no connection names it`)
  }
}

const unique = [...new Set(problems)]
console.log(`${files.length} files, ${covered.size} models, ${connections} connections, ${contacts} contacts explained, ${silent} without a source; ${powered.size} models with their supply, ${told.size} with faults, ${explained.size} with a description`)
if (process.argv.includes('--missing') || args.length) {
  const vendors = new Set(files.map((f) => read(f).vendor).filter(Boolean))
  const missing = [...families].filter(([id]) => vendors.has(id.split('.')[0]) && !covered.has(id) && !models.get(id).pins.length)
  if (missing.length) console.log(`${missing.length} models of these makers without connections: ${missing.slice(0, 60).map(([id]) => id).join(' ')}`)
}
if (unique.length) {
  console.log(`${unique.length} problems:\n${unique.slice(0, 80).join('\n')}`)
  process.exit(1)
}
