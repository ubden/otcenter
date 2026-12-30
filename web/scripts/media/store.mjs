// node scripts/media/store.mjs : the pictures of the Microsoft Store page, except the screenshots. Only drawings without
// a maker's name stand on them, so that nobody takes OTCenter for the product of a maker.
import { mkdirSync, writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { browser, esc, fonts, models, ROOT, stand, tool } from './lib.mjs'
import { INK, INK2, MARK, rail, wall } from './scene.mjs'

const TO = join(ROOT, 'installer/store/gorsel')
mkdirSync(TO, { recursive: true })

const WORDS = {
  tr: { head: ['Fabrikanızdaki', 'cihazlar', 'tek yerde.'], sub: ['PLC, panel ve IoT kartlarını izleyin,', 'yedekleyin ve yönetin.'] },
  en: { head: ['The devices', 'of your plant,', 'in one place.'], sub: ['Watch, back up and manage', 'PLCs, panels and IoT boards.'] },
}

const SHADE = `<defs>
  <filter id="soft" x="-20%" y="-20%" width="140%" height="150%" color-interpolation-filters="sRGB"><feDropShadow dx="0" dy="9" stdDeviation="11" flood-opacity=".5"/></filter>
  <filter id="deep" x="-30%" y="-30%" width="160%" height="170%" color-interpolation-filters="sRGB"><feDropShadow dx="0" dy="26" stdDeviation="36" flood-opacity=".55"/></filter>
  <radialGradient id="glow"><stop offset="0" stop-color="#4C7BE8" stop-opacity=".42"/><stop offset="1" stop-color="#4C7BE8" stop-opacity="0"/></radialGradient>
  <linearGradient id="gloss" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".13"/><stop offset=".5" stop-color="#fff" stop-opacity="0"/></linearGradient>
</defs>`

/** Devices with their middle on one line, spread evenly between two edges. */
function shelf(ids, left, right, middle, scale) {
  const wide = ids.reduce((sum, id) => sum + models.get(id).size.width * scale, 0)
  const gap = ids.length > 1 ? (right - left - wide) / (ids.length - 1) : 0
  let x = left
  return ids
    .map((id) => {
      const p = stand(id, x, middle + (models.get(id).size.height * scale) / 2, scale)
      x = p.right + gap
      return `<g filter="url(#soft)">${p.art}</g>`
    })
    .join('')
}

const single = (id, x, y, scale) => shelf([id], x - (models.get(id).size.width * scale) / 2, x, y, scale)

/** The mark as a module on a rail. Without words: it is mostly seen small. */
function logo(s) {
  const m = s * 0.64
  const at = (s - m) / 2
  return `${wall(s, s)}${SHADE}<circle cx="${s / 2}" cy="${s / 2}" r="${s * 0.62}" fill="url(#glow)"/>${rail(-4, s / 2 - s * 0.045, s + 8, s * 0.09)}
  <g filter="url(#deep)">${MARK(at, at, m)}</g><rect x="${at}" y="${at}" width="${m}" height="${m}" rx="${(m * 6) / 32}" fill="url(#gloss)"/>`
}

const W = 720
const H = 1080
const EDGE = 56
const SENSORS = [['temperature', 'motion'], ['leak', 'plug'], ['relay', 'contact']]
function poster({ head, sub }) {
  const [left, right] = [EDGE, W - EDGE]
  const lines = (list, y, step, size, look) => list.map((l, i) => `<text x="${EDGE}" y="${y + i * step}" ${look} font-size="${size}">${esc(l)}</text>`).join('')
  return `${wall(W, H)}${SHADE}
  ${MARK(EDGE, 58, 52)}<text x="${EDGE + 68}" y="96" class="d" font-size="35" letter-spacing="-.4" fill="${INK}">OTCenter</text>
  ${lines(head, 208, 74, 73, `class="d" letter-spacing="-2" fill="${INK}"`)}
  ${lines(sub, 409, 33, 24, `class="s" fill="${INK2}"`)}
  ${rail(-4, 569, W + 8, 22)}
  ${shelf(['generic.plc.modular', 'generic.gateway.din', 'generic.plc.compact', 'generic.gateway.din', 'generic.plc.modular'], left, right, 580, 1.42)}
  ${shelf(['generic.hmi.10'], left, right, 848, 1.42)}
  ${SENSORS.map((pair, i) => pair.map((name, k) => single(`generic.zigbee.${name}`, 506 + k * 116, 744 + i * 104, 1.42)).join('')).join('')}`
}

const sharp = await tool('sharp')
const b = await browser()
const page = await b.newPage({ deviceScaleFactor: 2 })
async function draw(name, w, h, body, faces = '') {
  await page.setViewportSize({ width: w, height: h })
  await page.setContent(`<style>body{margin:0}${faces}.d{font-family:D}.s{font-family:S}</style><svg xmlns="http://www.w3.org/2000/svg" style="display:block" width="${w}" height="${h}" viewBox="0 0 ${w} ${h}">${body}</svg>`)
  await page.evaluate(() => document.fonts.ready)
  const png = await sharp(await page.screenshot()).removeAlpha().png({ compressionLevel: 9 }).toBuffer()
  writeFileSync(join(TO, name), png)
  console.log(name, `${w * 2} x ${h * 2}, ${(png.length / 1024).toFixed(0)} KB`)
}

await draw('logo-1x1.png', 1080, 1080, logo(1080))
for (const [lang, words] of Object.entries(WORDS))
  await draw(`poster-2x3-${lang}.png`, W, H, poster(words), await fonts(`${JSON.stringify(words)}OTCenter`, [['D', 112, 640], ['S', 100, 500]]))
await b.close()
console.log('in', TO)
