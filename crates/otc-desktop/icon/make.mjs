// Draws otcenter.ico and the picture of the setup from the mark of the interface and from small.svg,
// with the installed Edge or Chrome:
//   node crates/otc-desktop/icon/make.mjs [--sheet <file.png>]
// The small sizes have a drawing of their own, because the lines of the mark would blur there.
import { execFileSync } from 'node:child_process'
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const here = dirname(fileURLToPath(import.meta.url))
const SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
const svg = (name) => `data:image/svg+xml;base64,${readFileSync(join(here, name)).toString('base64')}`
const drawings = SIZES.map((size) => [size, svg(size <= 24 ? 'small.svg' : '../../../web/public/icon.svg')])

const browser = [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  '/usr/bin/chromium',
  '/usr/bin/google-chrome',
].find(existsSync)
if (!browser) throw new Error('no browser found')

const temp = mkdtempSync(join(tmpdir(), 'otc-icon-'))
const run = (html, ...options) => {
  const page = join(temp, 'page.html')
  writeFileSync(page, `<!doctype html><meta charset="utf-8">${html}`)
  const always = ['--headless=new', '--disable-gpu', '--no-first-run', '--hide-scrollbars']
  return execFileSync(
    browser,
    [...always, `--user-data-dir=${join(temp, 'profile')}`, ...options, pathToFileURL(page).href],
    { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'], timeout: 60_000, maxBuffer: 1 << 26 },
  )
}

try {
  const page = run(
    `<body><script type="module">
      const out = []
      for (const [size, src] of ${JSON.stringify(drawings)}) {
        const img = new Image(size, size)
        img.src = src
        await img.decode()
        const canvas = Object.assign(document.createElement('canvas'), { width: size, height: size })
        const c = canvas.getContext('2d')
        c.drawImage(img, 0, 0, size, size)
        out.push({ size, png: canvas.toDataURL('image/png').split(',')[1],
          dots: btoa(Array.from(c.getImageData(0, 0, size, size).data, (n) => String.fromCharCode(n)).join('')) })
      }
      document.body.textContent = '<<' + JSON.stringify(out) + '>>'
    </script></body>`,
    '--virtual-time-budget=10000',
    '--dump-dom',
  )
  const drawn = JSON.parse(page.match(/&lt;&lt;(.*)&gt;&gt;/s)[1])

  // Old programs read only the large picture as PNG. The others are bitmaps, stored from the lowest line up.
  const images = drawn.map(({ size, png, dots }) => {
    if (size === 256) return Buffer.from(png, 'base64')
    const from = Buffer.from(dots, 'base64')
    const mask = Math.ceil(size / 32) * 4 * size
    const image = Buffer.alloc(40 + size * size * 4 + mask)
    image.writeUInt32LE(40, 0)
    image.writeInt32LE(size, 4)
    image.writeInt32LE(size * 2, 8)
    image.writeUInt16LE(1, 12)
    image.writeUInt16LE(32, 14)
    image.writeUInt32LE(size * size * 4 + mask, 20)
    for (let y = 0; y < size; y++)
      for (let x = 0; x < size; x++) {
        const [r, g, b, a] = from.subarray((y * size + x) * 4)
        image.set([b, g, r, a], 40 + ((size - 1 - y) * size + x) * 4)
      }
    return image
  })
  const head = Buffer.alloc(6 + 16 * images.length)
  head.writeUInt16LE(1, 2)
  head.writeUInt16LE(images.length, 4)
  let at = head.length
  images.forEach((image, i) => {
    const entry = 6 + 16 * i
    head[entry] = head[entry + 1] = drawn[i].size % 256
    head.writeUInt16LE(1, entry + 4)
    head.writeUInt16LE(32, entry + 6)
    head.writeUInt32LE(image.length, entry + 8)
    head.writeUInt32LE(at, entry + 12)
    at += image.length
  })
  writeFileSync(join(here, 'otcenter.ico'), Buffer.concat([head, ...images]))
  console.log(`otcenter.ico: ${SIZES.join(', ')} px, ${at} bytes`)
  writeFileSync(join(here, '../../../installer/mark.png'), images.at(-1))

  const sheet = process.argv.indexOf('--sheet')
  if (sheet > 0) {
    const ico = pathToFileURL(join(here, 'otcenter.ico')).href
    const row = (bg) =>
      `<div style="background:${bg};padding:12px;display:flex;gap:16px;align-items:end">${drawn
        .map(({ size, png }) => `<img src="data:image/png;base64,${png}" width="${size * (size < 48 ? 4 : 1)}" style="image-rendering:pixelated">`)
        .join('')}<img src="${ico}" width="32"></div>`
    run(`<body style="margin:0">${row('#e2e7e9')}${row('#080d11')}`, '--window-size=1300,560', `--screenshot=${process.argv[sheet + 1]}`)
  }
} finally {
  rmSync(temp, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 })
}
