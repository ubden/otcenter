// Films the built pages in a real browser: a small server, a drawn mouse pointer, and frames that become a moving picture.
import { createReadStream, existsSync, statSync } from 'node:fs'
import { createServer } from 'node:http'
import { extname, join, resolve, sep } from 'node:path'
import { browser, ROOT, tool } from './lib.mjs'

const PAGES = resolve(process.env.OTC_PAGES ?? join(ROOT, 'web/dist-pages'))
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.svg': 'image/svg+xml', '.json': 'application/json', '.woff2': 'font/woff2', '.png': 'image/png', '.webp': 'image/webp' }

/** Serves web/dist-pages under /otcenter/, as GitHub does. */
export function serve() {
  const server = createServer((req, res) => {
    const path = decodeURIComponent(new URL(req.url, 'http://x').pathname).replace(/^\/otcenter\//, '')
    let file = join(PAGES, path)
    if (!file.startsWith(PAGES + sep) && file !== PAGES) return res.writeHead(403).end()
    if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html')
    if (!existsSync(file)) return res.writeHead(404).end()
    res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream' })
    createReadStream(file).pipe(res)
  })
  return new Promise((done) => server.listen(0, '127.0.0.1', () => done({ at: `http://127.0.0.1:${server.address().port}/otcenter/`, close: () => server.close() })))
}

const POINTER = `(() => {
  if (window.__pointer) return
  const p = document.createElement('div'); window.__pointer = p
  p.style.cssText = 'position:fixed;left:0;top:0;z-index:2147483647;pointer-events:none;will-change:transform;transform:translate(-60px,-60px)'
  p.innerHTML = '<div style="position:absolute;left:-17px;top:-17px;width:34px;height:34px;border-radius:50%;background:#7FA6FF;opacity:0"></div><svg width="22" height="30" viewBox="0 0 22 30" style="position:absolute;left:-2px;top:-2px;filter:drop-shadow(0 2px 3px rgba(0,0,0,.45))"><path d="M2 2v20l5-4.6 3.4 8 4-1.7-3.4-7.8H18z" fill="#fff" stroke="#111" stroke-width="1.6" stroke-linejoin="round"/></svg>'
  const put = () => document.documentElement.append(p); document.documentElement ? put() : addEventListener('DOMContentLoaded', put)
  addEventListener('mousemove', (e) => { p.style.transform = 'translate(' + e.clientX + 'px,' + e.clientY + 'px)' }, true)
  addEventListener('mousedown', () => p.firstChild.animate([{ opacity: .75, transform: 'scale(.4)' }, { opacity: 0, transform: 'scale(1.25)' }], { duration: 520, easing: 'ease-out' }), true)
})()`

/** A page of the demo in one language and theme. With `pointer`, the mouse is drawn so that a film shows it. */
export async function open(chrome, { lang = 'tr', theme = 'dark', width = 1280, height = 760, scale = 1, pointer = false } = {}) {
  const context = await chrome.newContext({ viewport: { width, height }, deviceScaleFactor: scale, locale: lang === 'tr' ? 'tr-TR' : 'en-GB', timezoneId: 'Europe/Istanbul', reducedMotion: 'no-preference', colorScheme: theme })
  await context.addInitScript(`localStorage.setItem('otcenter', JSON.stringify({ state: { lang: '${lang}', theme: '${theme}' }, version: 0 }))`)
  if (pointer) await context.addInitScript(POINTER)
  const page = await context.newPage()
  page.on('pageerror', (e) => console.log('  page error:', e.message))
  let [x, y] = [width / 2, height / 2]
  const wait = (ms) => page.waitForTimeout(ms)
  const ease = (t) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2)
  /** Moves as a hand does: quick in the middle, slow at both ends. */
  async function move(tx, ty, ms = 650) {
    const [sx, sy, from] = [x, y, performance.now()]
    for (let t = 0; t < 1; ) {
      t = Math.min(1, (performance.now() - from) / ms)
      await page.mouse.move(sx + (tx - sx) * ease(t), sy + (ty - sy) * ease(t))
      await wait(12)
    }
    ;[x, y] = [tx, ty]
  }
  const centre = async (target) => {
    const el = typeof target === 'string' ? page.locator(target).first() : target
    await el.scrollIntoViewIfNeeded()
    const b = await el.boundingBox()
    if (!b) throw new Error(`nothing to see at ${target}`)
    return [b.x + b.width / 2, b.y + b.height / 2]
  }
  const over = async (target, ms) => move(...(Array.isArray(target) ? target : await centre(target)), ms)
  const click = async (target, ms) => {
    await over(target, ms)
    await wait(140)
    await page.mouse.click(x, y)
  }
  const drag = async (from, to, ms = 900) => {
    await over(from)
    await page.mouse.down()
    await wait(160)
    await over(to, ms)
    await wait(200)
    await page.mouse.up()
  }
  return { page, context, wait, move, over, click, drag }
}

/** Runs `act` and returns what the screen showed, each frame with the time it stood there. */
export async function film(page, act, gap = 70) {
  const cdp = await page.context().newCDPSession(page)
  const frames = []
  cdp.on('Page.screencastFrame', ({ data, metadata, sessionId }) => {
    cdp.send('Page.screencastFrameAck', { sessionId }).catch(() => {})
    const at = metadata.timestamp * 1000
    if (frames.length && at - frames.at(-1).at < gap) frames.at(-1).late = Buffer.from(data, 'base64')
    else frames.push({ at, png: Buffer.from(data, 'base64') })
  })
  await cdp.send('Page.startScreencast', { format: 'png', everyNthFrame: 1 })
  // Chrome drops a frame while the one before is on its way. If the page then stands still, nothing would show its last state.
  let looked = 0
  const watch = setInterval(async () => {
    const last = frames.at(-1)
    if (!last || last.at === looked || Date.now() - last.at < 220) return
    looked = last.at
    const shot = await cdp.send('Page.captureScreenshot', { format: 'png' }).catch(() => null)
    const png = shot && Buffer.from(shot.data, 'base64')
    if (png && frames.at(-1) === last && !png.equals(last.late ?? last.png)) frames.push({ at: (looked = Date.now()), png })
  }, 60)
  await act()
  await page.waitForTimeout(400)
  clearInterval(watch)
  const end = Date.now()
  await cdp.send('Page.stopScreencast')
  await cdp.detach()
  // What came just after a frame stands until the next one, so that a film never ends on a half-way picture.
  return frames.map((f, i) => ({ png: f.late ?? f.png, ms: Math.max(20, Math.round((frames[i + 1]?.at ?? end) - f.at)) }))
}

/** A GIF of the frames. `width` in pixels; `last` keeps the end on the screen before it begins again. */
export async function gif(frames, { width = 960, last = 1600, colours = 220, still = 4, crop } = {}) {
  const sharp = await tool('sharp')
  sharp.concurrency(2)
  const small = []
  for (const f of frames) small.push(await (crop ? sharp(f.png).extract(crop) : sharp(f.png)).resize({ width, kernel: 'lanczos3' }).removeAlpha().png({ compressionLevel: 1 }).toBuffer())
  const delay = frames.map((f, i) => (i === frames.length - 1 ? Math.max(f.ms, last) : f.ms))
  return sharp(small, { join: { animated: true } }).gif({ delay, loop: 0, colours, dither: 0.6, effort: 3, interFrameMaxError: still, interPaletteMaxError: 4 }).toBuffer()
}

export { browser }
