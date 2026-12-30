// node scripts/media/cover.mjs : the moving cover, in both languages, and the picture that shows when a link is shared.
import { join } from 'node:path'
import { browser, esc, fonts, OUT, save, stand, tool } from './lib.mjs'
import { ACCENT, GOOD, INK, INK2, MARK, rail, row, TROUBLE, WARN, wall } from './scene.mjs'

const WORDS = {
  tr: {
    title: 'OTCenter: Top #1 açık kaynak OT merkezi. PLC, HMI ve IoT cihazlarını tek yerden izleyin, yedekleyin ve yönetin.',
    top: 'Top #1 açık kaynak OT merkezi',
    head: ['Fabrikanızdaki', 'her cihaz,', 'tek yerde.'],
    sub: ['İzleyin, yedekleyin, programın her sürümünü saklayın.', 'Kendi bilgisayarınızda, bulutsuz.'],
    changed: 'Program dışarıdan değişti',
    kept: 'Yeni sürüm kaydedildi',
  },
  en: {
    title: 'OTCenter: Top #1 open-source OT center. See, back up and manage PLCs, HMIs and IoT devices from one place.',
    top: 'Top #1 open-source OT center',
    head: ['Every device', 'in your plant,', 'in one place.'],
    sub: ['Watch them, back them up, keep every program version.', 'On your own computer, without a cloud.'],
    changed: 'Program changed from outside',
    kept: 'New version saved',
  },
}

const W = 1280
const H = 640
const BUS = 'siemens.s7-1500.cpu-1516-3'
const upper = () =>
  row([BUS, 14, 'mitsubishi.iq-r.r04cpu', 14, 'rockwell.compactlogix-5380.l306er', 14, 'omron.nx102.9000', 14, 'schneider.m241.tm241c24r', 14, 'siemens.s7-1200.cpu-1214c'], 632, 292, 1.28)
const lower = () =>
  row(['delta.dvp-es3.dvp32es300r', 24, 'fatek.fbs.fbs-14ma', 24, 'ls.xbc.xbc-dr14e', 24, 'abb.ac500.pm5650', 24, 'shelly.pro.1pm', 42, 'weintek.cmt.cmt3072', 42, 'raspberry-pi.pi-5.pi-5', 34, 'espressif.esp32.devkitc-v4'], 56, 588, 1.28)

function middle(placed, reach) {
  // Rail devices hang with their middle on the rail, whatever their height.
  return placed.map((p) => {
    const model = p.h
    return { ...p, shift: reach - (p.top + model / 2) }
  })
}
const put = (p, extra = '') => `<g transform="translate(0 ${p.shift.toFixed(1)})"${extra}>${p.art}</g>`

function screen(p, moving) {
  // The picture on the panel: three fill levels and a line that is being drawn.
  const s = 1.28
  const [x, y] = [p.left + 22.67 * s, p.top + p.shift + 29.57 * s]
  const [w, h] = [154.97 * s, 87.17 * s]
  const bars = [0.62, 0.44, 0.78]
  return `<g transform="translate(${x.toFixed(1)} ${y.toFixed(1)})"><rect width="${w}" height="${h}" fill="#0F1C24"/><rect width="${w}" height="15" fill="#1F4A66"/><circle cx="${w - 10}" cy="7.5" r="3" fill="${GOOD}"/><rect x="8" y="5" width="46" height="5" rx="2" fill="#fff" opacity=".8"/>
  ${bars.map((b, i) => `<g transform="translate(${12 + i * 27} 24)"><rect width="19" height="78" rx="3" fill="#1B2F3B" stroke="#365466" stroke-width=".8"/><rect class="${moving ? `lv lv${i}` : ''}" x="2" y="${76 - 72 * b}" width="15" height="${72 * b}" rx="2" fill="#4FA3D1"/></g>`).join('')}
  <g transform="translate(100 24)"><rect width="90" height="50" rx="3" fill="#132630"/><path d="M4 36 L14 30 L24 33 L34 20 L44 24 L54 14 L64 19 L74 11 L86 15" fill="none" stroke="${GOOD}" stroke-width="2" stroke-linejoin="round" class="${moving ? 'trend' : ''}" pathLength="100"/><rect y="57" width="41" height="21" rx="4" fill="#1C6B41"/><rect x="49" y="57" width="41" height="21" rx="4" fill="#42525C"/></g></g>`
}

function scene(words, { moving, height = H }) {
  const above = middle(upper(), 206)
  const below = middle(lower(), 494)
  const story = above.find((p) => p.id === 'omron.nx102.9000')
  const panel = below.find((p) => p.id.startsWith('weintek'))
  const sick = stand(story.id, story.left, story.top + story.h, 1.28, { lamps: TROUBLE })
  const cx = story.left + story.w / 2
  const chip = (cls, colour, text, wide) =>
    `<g class="${cls}" transform="translate(${cx - wide / 2} 62)"><rect width="${wide}" height="34" rx="17" fill="#0E161B" stroke="${colour}" stroke-opacity=".65"/><circle cx="18" cy="17" r="4.5" fill="${colour}"/><text x="31" y="22" class="s" font-size="14.5" fill="${INK}">${esc(text)}</text><path d="M${wide / 2 - 6} 34l6 7 6-7" fill="#0E161B" stroke="${colour}" stroke-opacity=".65"/></g>`
  const wide = (text) => text.length * 7.35 + 48
  return `${wall(W, height)}
  ${rail(610, 197, 700, 18)}${rail(-10, 485, 1300, 18)}
  ${moving ? `<g class="pulse"><rect x="0" y="493" width="120" height="2.4" rx="1.2" fill="${GOOD}" opacity=".9"/></g>` : ''}
  <circle class="ill" cx="${cx}" cy="206" r="130" fill="url(#halo)"${moving ? '' : ' opacity=".9"'}/>
  ${above.map((p) => (p === story ? `${put(p)}<g class="ill">${put({ ...sick, shift: p.shift })}</g>` : put(p))).join('')}
  ${below.map((p) => put(p)).join('')}${screen(panel, moving)}
  ${moving ? chip('c1', WARN, words.changed, wide(words.changed)) + chip('c2', GOOD, words.kept, wide(words.kept)) : chip('', WARN, words.changed, wide(words.changed))}
  ${MARK(56, 50, 40)}<text x="108" y="79" class="d" font-size="27" fill="${INK}">OTCenter</text><rect x="252" y="55" width="1.5" height="30" fill="${INK2}" opacity=".45"/><text x="268" y="76" class="s" font-size="18.5" fill="${ACCENT}">${esc(words.top)}</text>
  ${words.head.map((l, i) => `<text x="54" y="${168 + i * 62}" class="d" font-size="60" letter-spacing="-1.6" fill="${INK}">${esc(l)}</text>`).join('')}
  <text x="56" y="334" class="s" font-size="19" fill="${INK2}">${esc(words.sub[0])}</text><text x="56" y="360" class="s" font-size="19" fill="${INK2}">${esc(words.sub[1])}</text>`
}

const MOTION = `
@keyframes ill{0%,26%,72%,100%{opacity:0}31%,66%{opacity:1}}
@keyframes c1{0%,27%,56%,100%{opacity:0;transform:translateY(8px)}32%,52%{opacity:1;transform:none}}
@keyframes c2{0%,56%,92%,100%{opacity:0;transform:translateY(8px)}61%,88%{opacity:1;transform:none}}
@keyframes run{from{transform:translateX(-140px)}to{transform:translateX(1300px)}}
@keyframes lv{0%,100%{transform:scaleY(1)}50%{transform:scaleY(.62)}}
@keyframes trend{from{stroke-dashoffset:100}to{stroke-dashoffset:0}}
.ill{animation:ill 11s infinite}.pulse{animation:run 5.5s cubic-bezier(.4,.1,.6,.9) infinite}
.c{animation:11s infinite}.lv{transform-box:fill-box;transform-origin:50% 100%;animation:lv 6s ease-in-out infinite}.lv1{animation-duration:4.6s}.lv2{animation-duration:7.7s}
.trend{stroke-dasharray:100;animation:trend 5.5s linear infinite}
@keyframes f1{0%,27%,56%,100%{opacity:0}32%,52%{opacity:1}}
@keyframes f2{0%,56%,92%,100%{opacity:0}61%,88%{opacity:1}}`
/** Who wants less motion still gets the story, as soft changes in place. */
const CALM = '@media (prefers-reduced-motion:reduce){.pulse,.lv,.trend{animation:none}.pulse{opacity:0}.c1{animation-name:f1}.c2{animation-name:f2}}'

for (const [lang, words] of Object.entries(WORDS)) {
  const letters = JSON.stringify(words) + 'OTCenter'
  const faces = await fonts(letters, [['D', 112, 640], ['S', 100, 500]])
  const type = `${faces}.d{font-family:D,"Segoe UI",sans-serif}.s{font-family:S,"Segoe UI",sans-serif}`
  const chips = '.c1{animation:c1 11s infinite}.c2{animation:c2 11s infinite}'
  // A chip has a place of its own, so what moves is a group inside it.
  const body = scene(words, { moving: true }).replace(/<g class="(c[12])" transform="([^"]+)">([\s\S]*?)<\/g>/g, '<g transform="$2"><g class="$1">$3</g></g>')
  save(`kapak-${lang}.svg`, `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${W} ${H}" role="img" aria-label="${esc(words.title)}"><title>${esc(words.title)}</title><style>${type}${MOTION}${chips}${CALM}</style>${body}</svg>`)
}

const sharp = await tool('sharp')
const b = await browser()
const page = await b.newPage({ viewport: { width: W, height: H }, deviceScaleFactor: 2 })
for (const [lang, name] of [['tr', 'paylasim.png'], ['en', 'paylasim-en.png']]) {
  const words = WORDS[lang]
  const faces = await fonts(JSON.stringify(words) + 'OTCenter', [['D', 112, 640], ['S', 100, 500]])
  await page.setContent(`<style>body{margin:0}${faces}.d{font-family:D}.s{font-family:S}</style><svg xmlns="http://www.w3.org/2000/svg" width="${W}" height="${H}" viewBox="0 0 ${W} ${H}">${scene(words, { moving: false })}</svg>`)
  await page.evaluate(() => document.fonts.ready)
  const shot = await page.screenshot()
  save(name, await sharp(shot).resize(W, H).png({ compressionLevel: 9 }).toBuffer())
}
await b.close()
console.log('in', join(OUT))
