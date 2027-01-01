// node scripts/media/readme.mjs [--check] : fills the brand cards and the comparison into README.md and README.en.md.
import { spawnSync } from 'node:child_process'
import { readFileSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { ROOT, vendors } from './lib.mjs'
import { PRODUCTS, ROWS } from '../../src/site/compare.ts'

const CARDS = ['siemens', 'mitsubishi', 'omron', 'rockwell', 'schneider', 'abb', 'delta', 'weintek', 'ls', 'fatek', 'raspberry-pi', 'espressif', 'shelly', 'sonoff']
const PAGE = 'https://ubden.github.io/otcenter/kutuphane/'
const SIGN = { yes: '✅', partly: '🟡', no: '❌', unknown: '❔' }
const WORDS = {
  tr: {
    count: (m, f) => `${m} model, ${f} aile`,
    rest: (names) => `**Ayrıca:** ${names}.`,
    table: 'Tablo ve kaynaklar',
    row: 'Özellik',
    legend: '✅ var · 🟡 sınırlı · ❌ yok · ❔ açık belgelerde bulunamadı. İşarete tıklayınca okunan kaynak açılır.',
  },
  en: {
    count: (m, f) => `${m} models, ${f} families`,
    rest: (names) => `**Also:** ${names}.`,
    table: 'Table and sources',
    row: 'Feature',
    legend: '✅ yes · 🟡 limited · ❌ no · ❔ not found in public documents. A mark links to the source that was read.',
  },
}
const models = (v) => v.families.reduce((n, f) => n + f.models.length, 0)

function brands(t) {
  const cell = (id) => {
    const v = vendors.get(id)
    const name = v.name.replace(/ \(.*/, '')
    return `<td width="50%"><a href="${PAGE}?marka=${id}"><img width="420" src="docs/gorsel/marka-${id}.svg" alt="${name}"></a><br><sub><b>${name}</b> · ${t.count(models(v), v.families.length)}</sub></td>`
  }
  const rows = []
  for (let i = 0; i < CARDS.length; i += 2) rows.push(`<tr>\n${CARDS.slice(i, i + 2).map(cell).join('\n')}\n</tr>`)
  const others = [...vendors.values()].filter((v) => !CARDS.includes(v.id) && v.id !== 'generic')
  others.sort((a, b) => a.name.localeCompare(b.name, 'en', { sensitivity: 'base' }))
  return `<table>\n${rows.join('\n')}\n</table>\n\n${t.rest(others.map((v) => `[${v.name}](${PAGE}?marka=${v.id})`).join(', '))}`
}

function compared(lang, t) {
  const cell = (c) => (c.source ? `[${SIGN[c.answer]}](${c.source})` : SIGN[c.answer])
  const lines = [
    `| ${t.row} | ${PRODUCTS.map((p) => (p.id === 'otcenter' ? `**${p.name}**` : p.name)).join(' | ')} |`,
    `|---|${PRODUCTS.map(() => ':-:').join('|')}|`,
    ...ROWS.map((r) => `| ${r.name[lang]} | ${PRODUCTS.map((p) => cell(r.cells[p.id])).join(' | ')} |`),
  ]
  return `<details>\n<summary><b>${t.table}</b></summary>\n\n${lines.join('\n')}\n\n${t.legend}\n\n</details>`
}

/** How much the full-screen view knows, as the checker counts it, also while it still finds mistakes. */
const [, documented, connections] = spawnSync(process.execPath, [join(ROOT, 'technical/check.mjs')], { encoding: 'utf8' })
  .stdout.match(/(\d+) models, (\d+) connections/)
  .map(Number)

let wrong = 0
for (const [lang, file] of [['tr', 'README.md'], ['en', 'README.en.md']]) {
  const at = join(ROOT, file)
  const old = readFileSync(at, 'utf8').replace(/\r\n/g, '\n')
  let text = old
  for (const [name, block] of [['brands', brands(WORDS[lang])], ['compare', compared(lang, WORDS[lang])]]) {
    const [from, to] = [`<!-- ${name}:start -->`, `<!-- ${name}:end -->`]
    const [i, j] = [text.indexOf(from), text.indexOf(to)]
    if (i < 0 || j < i) throw new Error(`${file} has no place for ${name}`)
    text = `${text.slice(0, i + from.length)}\n${block}\n${text.slice(j)}`
  }
  text = text
    .replace(/\d+ modelin \d+ bağlantısı/, `${documented} modelin ${connections} bağlantısı`)
    .replace(/\d+ connections of \d+ models/, `${connections} connections of ${documented} models`)
  if (text === old) continue
  if (process.argv.includes('--check')) wrong += console.log(`${file} is not up to date`) ?? 1
  else writeFileSync(at, text)
}
process.exitCode = wrong ? 1 : 0
