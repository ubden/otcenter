// Contact sheet of device drawings, to look at them side by side in true proportion.
//   node scripts/sheet.mjs <id prefix> [--state run|stop|error|off] [--scale 3] [--cols auto]
// Writes ../target/sheets/<prefix>.png with the installed Edge or Chrome.
import { execFileSync } from 'node:child_process'
import { existsSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from 'node:fs'
import { dirname, join, resolve } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'
import { drawDevice, SHOWCASE, templates } from '../src/drawings/index.ts'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '../..')
const args = process.argv.slice(2)
const option = (name, fallback) => (args.includes(name) ? args[args.indexOf(name) + 1] : fallback)
const prefix = args[0]?.startsWith('--') || !args[0] ? '' : args[0]
const scale = Number(option('--scale', 3))
const width = Number(option('--width', 1500))
const state = option('--state', 'run')
const lamps = {
  run: SHOWCASE,
  stop: { ...SHOWCASE, run: false, stop: true, warning: true },
  error: { ...SHOWCASE, error: true },
  off: Object.fromEntries(Object.keys(SHOWCASE).map((k) => [k, false])),
}[state]

const models = readdirSync(join(root, 'library'))
  .filter((f) => f.endsWith('.json'))
  .flatMap((f) => JSON.parse(readFileSync(join(root, 'library', f), 'utf8')).families)
  .flatMap((f) => f.models)
  .map((m) => ({ ports: [], ...m, drawing: { params: {}, ...m.drawing } }))
  .filter((m) => m.id.startsWith(prefix))
if (!models.length) throw new Error(`no model starts with "${prefix}"`)
const missing = [...new Set(models.map((m) => m.drawing.template).filter((t) => !templates[t]))]
if (missing.length) console.log(`no drawing yet for: ${missing.join(', ')}`)

// Rows of figures, so that the height is known for the screenshot.
let x = 0
let row = 0
let height = 20
for (const m of models) {
  const w = Math.max((m.size.width + 6) * scale, 130) + 24
  if (x + w > width) {
    height += row + 20
    x = 0
    row = 0
  }
  x += w
  row = Math.max(row, (m.size.height + 6) * scale + 40)
}
height += row + 20

const figures = models
  .map((m) => {
    const svg = drawDevice(m, lamps)
    const bad = svg.match(/NaN|undefined/)
    if (bad) console.log(`${m.id}: drawing contains ${bad[0]}`)
    return `<figure style="width:${Math.max((m.size.width + 6) * scale, 130)}px"><div>${svg.replace(/width="[\d.]+mm" height="[\d.]+mm"/, `width="${(m.size.width + 6) * scale}" height="${(m.size.height + 6) * scale}"`)}</div><figcaption>${m.id.split('.').slice(1).join('.')}<br>${m.size.width} x ${m.size.height}</figcaption></figure>`
  })
  .join('')
const html = `<!doctype html><meta charset="utf-8"><style>body{margin:10px;background:#EDEFF1;font:11px Arial}main{display:flex;flex-wrap:wrap;align-items:flex-end;width:${width}px}figure{margin:10px 12px;}figcaption{color:#444;height:28px;margin-top:4px}</style><main>${figures}</main>`

const out = join(root, 'target/sheets')
mkdirSync(out, { recursive: true })
const name = `${prefix || 'all'}${state === 'run' ? '' : `-${state}`}`
const page = join(out, `${name}.html`)
const png = join(out, `${name}.png`)
writeFileSync(page, html)
const browser = [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  '/usr/bin/chromium',
  '/usr/bin/google-chrome',
].find(existsSync)
if (!browser) throw new Error(`no browser found; open ${page} by hand`)
execFileSync(browser, [
  '--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run', `--user-data-dir=${join(out, `.profile-${process.pid}`)}`,
  `--window-size=${width + 40},${Math.ceil(height) + 20}`, `--screenshot=${png}`, pathToFileURL(page).href,
], { stdio: 'ignore', timeout: 60_000 })
console.log(`${models.length} models: ${png}`)
