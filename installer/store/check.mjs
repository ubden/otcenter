// Checks the texts and pictures of the Microsoft Store page against the limits of Partner Center.
//
//   node installer/store/check.mjs [--write] [<folder>]
//
//   --write   puts the counted lengths into the files
//
// Every field is a heading "## Name", a line with the limit and the length, and a block of text.
// Limits, read in December 2026:
// https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/add-and-edit-store-listing-info
// https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msi/create-app-submission

import fs from 'node:fs'
import path from 'node:path'
import { parseArgs } from 'node:util'

const root = path.join(import.meta.dirname, '../..')
const LISTING = {
  Description: { max: 10000, need: true, noAddress: true },
  "What's new in this version": { max: 1500 },
  'Product features': { lines: 20, max: 200 },
  // 1000 are taken, but some pages of the Store show only the first 270.
  'Short description': { max: 270 },
  'Minimum system requirements': { lines: 11, max: 200 },
  'Recommended system requirements': { lines: 11, max: 200 },
  'Search terms': { lines: 7, max: 40, words: 21 },
  'Copyright and trademark info': { max: 200 },
  'Applicable license terms': { max: 10000, need: true },
  'Developed by': { max: 255 },
  'Screenshot captions': { lines: 10, max: 200 },
}
const FILES = {
  'listing.en.md': LISTING,
  'listing.tr.md': LISTING,
  'submission.md': { 'Notes for certification': { max: 2000, need: true } },
}
/** Partner Center takes both sizes, the larger one stays sharp. */
const PICTURES = {
  'logo-1x1.png': [2160, 2160],
  'poster-2x3-en.png': [1440, 2160],
  'poster-2x3-tr.png': [1440, 2160],
}
const LARGEST = 50 * 1024 * 1024

const count = (rule, text) => {
  const lines = text ? text.split('\n') : []
  const longest = Math.max(0, ...lines.map((l) => l.length))
  return rule.lines ? [lines.length, longest] : [1, text.length]
}

const summary = (file, rule, text) => {
  const [n, longest] = count(rule, text)
  const turkish = file !== 'listing.en.md'
  if (rule.lines) {
    return turkish
      ? `Sınır: ${rule.lines} satır, satırda ${rule.max} karakter. Şimdi: ${n} satır, en uzunu ${longest}.`
      : `Limit: ${rule.lines} lines of ${rule.max} characters. Now: ${n} lines, the longest has ${longest}.`
  }
  return turkish ? `Sınır: ${rule.max} karakter. Şimdi: ${longest}.` : `Limit: ${rule.max} characters. Now: ${longest}.`
}

/** The Store allows no names of other products among the search terms. */
function makers() {
  const folder = path.join(root, 'library')
  return fs
    .readdirSync(folder)
    .filter((f) => f.endsWith('.json') && f !== 'generic.json')
    .map((f) => JSON.parse(fs.readFileSync(path.join(folder, f), 'utf8')).vendor.name.split(' ')[0].toLowerCase())
    .filter((name) => name !== 'industrial') // "Industrial Shields"
}

function wrong(name, rule, text) {
  const [n, longest] = count(rule, text)
  const lines = text.split('\n')
  const found = []
  if (rule.need && !text) found.push('is empty, but needed')
  if (longest > rule.max) found.push(`${longest} characters, the limit is ${rule.max}`)
  if (rule.lines && n > rule.lines) found.push(`${n} lines, the limit is ${rule.lines}`)
  if (rule.lines && text && lines.some((l) => !l.trim())) found.push('has an empty line')
  if (/#1|!|\p{Extended_Pictographic}(?<![®©™])/u.test(text)) found.push('has a "#1", an exclamation mark or an emoji')
  if (rule.noAddress && /https?:|www\.|\w\.com\b/i.test(text)) found.push('has an address; they have fields of their own')
  if (rule.words) {
    const words = new Set(text.toLowerCase().split(/\s+/))
    if (words.size > rule.words) found.push(`${words.size} different words, the limit is ${rule.words}`)
    const maker = makers().find((m) => words.has(m))
    if (maker) found.push(`names a maker: ${maker}`)
  }
  return found.map((f) => `${name}: ${f}`)
}

function texts(folder, write) {
  const found = []
  for (const [file, rules] of Object.entries(FILES)) {
    const at = path.join(folder, file)
    const parts = fs.readFileSync(at, 'utf8').replaceAll('\r', '').split(/^(?=## )/m)
    const seen = new Set()
    const next = parts.map((part) => {
      const name = part.match(/^## (.+)/)?.[1].split(' · ')[0]
      const rule = rules[name]
      if (!rule) return part
      const field = part.match(/^(## .+\n\n)(.*)(\n[\s\S]*?```text\n)([\s\S]*?)\n?```/)
      if (!field) {
        found.push(`${file}, ${name}: no line with the length or no block of text`)
        return part
      }
      seen.add(name)
      const [all, heading, line, before, text] = field
      found.push(...wrong(`${file}, ${name}`, rule, text))
      const now = summary(file, rule, text)
      if (line === now) return part
      if (!write) found.push(`${file}, ${name}: the length in the file is old, use --write`)
      return `${heading}${now}${before}${all.slice(heading.length + line.length + before.length)}${part.slice(all.length)}`
    })
    for (const name of Object.keys(rules)) if (!seen.has(name)) found.push(`${file}, ${name}: missing`)
    if (write) fs.writeFileSync(at, next.join(''))
  }
  return found
}

function pictures(folder) {
  return Object.entries(PICTURES).flatMap(([name, [w, h]]) => {
    const at = path.join(folder, 'gorsel', name)
    if (!fs.existsSync(at)) return [`gorsel/${name}: missing, see web/scripts/media/store.mjs`]
    const b = fs.readFileSync(at)
    if (b.toString('latin1', 1, 4) !== 'PNG') return [`gorsel/${name}: not a PNG`]
    const [x, y] = [b.readUInt32BE(16), b.readUInt32BE(20)]
    if (x !== w || y !== h) return [`gorsel/${name}: ${x} x ${y}, must be ${w} x ${h}`]
    return b.length > LARGEST ? [`gorsel/${name}: larger than 50 MB`] : []
  })
}

const { values, positionals } = parseArgs({ options: { write: { type: 'boolean' } }, allowPositionals: true })
const folder = path.resolve(positionals[0] ?? import.meta.dirname)
const found = [...texts(folder, values.write), ...pictures(folder)]
if (found.length) {
  console.error(found.join('\n'))
  process.exitCode = 1
} else {
  console.log(`Mağaza metinleri ve görselleri sınırların içinde.\n  The texts and pictures of the Store are within the limits.`)
}
