// node scripts/media/compare.mjs : the comparison with other products as a picture, from the same data as the page.
import { esc, fonts, save } from './lib.mjs'
import { ACCENT, GOOD, INK, INK2, INK3, wall, WARN } from './scene.mjs'
import { PRODUCTS, READ_ON, ROWS } from '../../src/site/compare.ts'

const WORDS = {
  tr: { title: 'OTCenter ve benzer ürünler', yes: 'Var', partly: 'Sınırlı', no: 'Yok', unknown: 'Açık belgelerde bulunamadı', read: 'Herkese açık belgelerden, okuma tarihi', locale: 'tr-TR' },
  en: { title: 'OTCenter and similar products', yes: 'Yes', partly: 'Limited', no: 'No', unknown: 'Not found in public documents', read: 'From public documents, read on', locale: 'en-GB' },
}
const W = 1280
const LEFT = 430
const TOP = 172
const ROW = 45

/** Each answer has a shape of its own, so it can be read without its colour. */
export const sign = (answer, x, y) =>
  ({
    yes: `<circle cx="${x}" cy="${y}" r="12" fill="${GOOD}"/><path d="M${x - 5.5} ${y + 0.4}l3.8 3.9 7.2-8" fill="none" stroke="#10231A" stroke-width="2.6" stroke-linecap="round" stroke-linejoin="round"/>`,
    partly: `<circle cx="${x}" cy="${y}" r="10.8" fill="none" stroke="${WARN}" stroke-width="2.4"/><path d="M${x} ${y - 10.8}a10.8 10.8 0 0 0 0 21.6z" fill="${WARN}"/>`,
    no: `<path d="M${x - 6} ${y - 6}l12 12m0-12l-12 12" stroke="${INK3}" stroke-width="2.4" stroke-linecap="round"/>`,
    unknown: `<circle cx="${x}" cy="${y}" r="10.8" fill="none" stroke="${INK3}" stroke-width="1.6" stroke-dasharray="2.6 3.2"/><text x="${x}" y="${y + 5}" text-anchor="middle" class="s" font-size="14" fill="${INK3}">?</text>`,
  })[answer]

const col = (W - LEFT - 28) / PRODUCTS.length
const at = (i) => LEFT + col * (i + 0.5)
const H = TOP + ROW * ROWS.length + 78

for (const [lang, t] of Object.entries(WORDS)) {
  const day = new Intl.DateTimeFormat(t.locale, { dateStyle: 'long' }).format(new Date(`${READ_ON}T12:00:00`))
  const text = [t.title, t.yes, t.partly, t.no, t.unknown, t.read, day, '?.:', ...PRODUCTS.flatMap((p) => [p.name, p.maker]), ...ROWS.map((r) => r.name[lang])].join('')
  const faces = await fonts(text, [['D', 112, 640], ['S', 100, 500], ['B', 100, 650]])
  const heads = PRODUCTS.map((p, i) => {
    const ours = p.id === 'otcenter'
    return `<text x="${at(i)}" y="126" text-anchor="middle" class="${ours ? 'd' : 'b'}" font-size="${ours ? 18.5 : 15.5}" fill="${INK}">${esc(p.name)}</text><text x="${at(i)}" y="147" text-anchor="middle" class="s" font-size="12.5" fill="${INK3}">${esc(p.maker)}</text>`
  }).join('')
  const rows = ROWS.map((r, i) => {
    const y = TOP + ROW * i
    return `<line x1="32" x2="${W - 28}" y1="${y}" y2="${y}" stroke="#fff" stroke-opacity=".09"/><text x="34" y="${y + ROW / 2 + 5.5}" class="s" font-size="16.5" fill="${INK}">${esc(r.name[lang])}</text>${PRODUCTS.map((p, c) => sign(r.cells[p.id].answer, at(c), y + ROW / 2)).join('')}`
  }).join('')
  let x = 34
  const legend = ['yes', 'partly', 'no', 'unknown']
    .map((a) => {
      const g = `${sign(a, x + 12, H - 36)}<text x="${x + 32}" y="${H - 31}" class="s" font-size="14.5" fill="${INK2}">${esc(t[a])}</text>`
      x += 32 + t[a].length * 7.6 + 30
      return g
    })
    .join('')
  save(`karsilastirma-${lang}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(t.title)}"><title>${esc(t.title)}</title><style>${faces}.d{font-family:D,"Segoe UI",sans-serif}.s{font-family:S,"Segoe UI",sans-serif}.b{font-family:B,"Segoe UI",sans-serif}</style><clipPath id="r"><rect width="${W}" height="${H}" rx="22"/></clipPath><g clip-path="url(#r)">${wall(W, H)}
  <rect x="${at(0) - col / 2 + 4}" y="88" width="${col - 8}" height="${H - 88 - 66}" rx="16" fill="${ACCENT}" fill-opacity=".13" stroke="${ACCENT}" stroke-opacity=".5"/>
  <text x="34" y="66" class="d" font-size="32" letter-spacing="-.6" fill="${INK}">${esc(t.title)}</text>${heads}${rows}${legend}
  <text x="${W - 30}" y="${H - 31}" text-anchor="end" class="s" font-size="13" fill="${INK3}">${esc(`${t.read}: ${day}`)}</text></g></svg>`)
}
