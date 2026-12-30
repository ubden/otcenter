import type { Picture } from './picture'

/** Where red, green and blue lie in a pixel of 32 bits, the lowest byte first. */
type Shifts = readonly [number, number, number]
/** As the virtual panel announces it. */
const ANNOUNCED: Shifts = [16, 8, 0]
/** What noVNC asks for. A recording holds the pixels as the browser of that day wanted them. */
export const OF_NOVNC: Shifts = [0, 8, 16]

const STRIP = 16
const VERSION = 'RFB 003.008\n'

function joined(...parts: Uint8Array[]): Uint8Array {
  const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0))
  let at = 0
  for (const p of parts) {
    out.set(p, at)
    at += p.length
  }
  return out
}
const byte = 0xff
const u16 = (n: number) => [n >> 8, n & byte]
const u32 = (n: number) => [...u16(n >>> 16), ...u16(n & 0xffff)]
const ascii = (s: string) => Uint8Array.from(s, (c) => c.charCodeAt(0))

function encoded(p: Picture, [x, y, w, h]: number[], [red, green, blue]: Shifts): Uint8Array {
  const out = new Uint32Array(w! * h!)
  let at = 0
  for (let j = y!; j < y! + h!; j++)
    for (let i = j * p.w + x!; i < j * p.w + x! + w!; i++) {
      const color = p.px[i]!
      out[at++] = ((color >> 16) << red) | (((color >> 8) & byte) << green) | ((color & byte) << blue)
    }
  return new Uint8Array(out.buffer)
}

/** Where two pictures differ, strip by strip and no wider than necessary. */
export function differences(old: Picture | undefined, now: Picture): number[][] {
  const out: number[][] = []
  for (let y = 0; y < now.h; y += STRIP) {
    const h = Math.min(STRIP, now.h - y)
    let [left, right] = old ? [now.w, -1] : [0, now.w - 1]
    for (let i = y * now.w; old && i < (y + h) * now.w; i++) {
      if (old.px[i] === now.px[i]) continue
      const x = i % now.w
      if (x < left) left = x
      if (x > right) right = x
    }
    if (right >= left) out.push([left, y, right - left + 1, h])
  }
  return out
}

/** An answer with all changes, or nothing when there are none. */
export function update(old: Picture | undefined, now: Picture, format: Shifts): Uint8Array | undefined {
  const rects = differences(old, now)
  if (!rects.length) return undefined
  const parts = rects.flatMap((r) => [Uint8Array.from([...r.flatMap(u16), ...u32(0)]), encoded(now, r, format)])
  return joined(Uint8Array.from([0, 0, ...u16(rects.length)]), ...parts)
}

const init = (p: Picture, name: string) =>
  joined(
    Uint8Array.from([...u16(p.w), ...u16(p.h), 32, 24, 0, 1, 0, byte, 0, byte, 0, byte, ...ANNOUNCED, 0, 0, 0]),
    Uint8Array.from(u32(name.length)),
    ascii(name),
  )

interface Source {
  picture: () => Picture
  touch: (x: number, y: number, pressed: boolean) => void
}

/** Steps of the greeting: what the browser sends, and what it hears then. */
type Step = 'version' | 'security' | 'shared' | 'open'

/**
 * The side of the panel in a VNC session, as far as the interface needs it: version 3.8, no password,
 * raw pixels. It asks for no password because the server of OTCenter does not either: it has checked the
 * person before.
 */
export class Rfb {
  private step: Step = 'version'
  private waiting: Uint8Array = new Uint8Array(0)
  private format: Shifts = ANNOUNCED
  /** The browser has asked for changes and was told of none yet. */
  private asked = false
  private shown: Picture | undefined

  constructor(
    private source: Source,
    private send: (data: Uint8Array) => void,
    /** Without it touches are not passed on. */
    private control: boolean,
  ) {}

  begin() {
    this.send(ascii(VERSION))
  }

  /** Takes what the browser sends, in pieces of any size. */
  take(data: Uint8Array) {
    this.waiting = joined(this.waiting, data)
    for (let n = this.next(); n > 0; n = this.next()) this.waiting = this.waiting.slice(n)
  }

  /** Tells what has changed since the last time, if somebody waits for it. */
  tick() {
    if (!this.asked) return
    const now = this.source.picture()
    const news = update(this.shown, now, this.format)
    if (!news) return
    this.asked = false
    this.shown = now
    this.send(news)
  }

  /** Reads one message and says how long it was. Nothing while it is not complete. */
  private next(): number {
    const { waiting: b } = this
    const has = (n: number) => b.length >= n
    switch (this.step) {
      case 'version':
        if (!has(VERSION.length)) return 0
        this.send(Uint8Array.of(1, 1))
        this.step = 'security'
        return VERSION.length
      case 'security':
        if (!has(1)) return 0
        this.send(Uint8Array.of(0, 0, 0, 0))
        this.step = 'shared'
        return 1
      case 'shared':
        if (!has(1)) return 0
        this.send(init(this.source.picture(), 'OTCenter'))
        this.step = 'open'
        return 1
      default:
        return has(1) ? this.message(b, has) : 0
    }
  }

  private message(b: Uint8Array, has: (n: number) => boolean): number {
    const at = (i: number) => (b[i]! << 8) | b[i + 1]!
    switch (b[0]) {
      case 0: // The pixels it wants.
        if (!has(20)) return 0
        // Browsers want 32 bits like everybody; only the order of the colours differs.
        if (b[4] === 32) this.format = [b[14]!, b[15]!, b[16]!]
        this.shown = undefined
        return 20
      case 2: // The encodings it knows. Every one knows raw pixels.
        return has(4) && has(4 + 4 * at(2)) ? 4 + 4 * at(2) : 0
      case 3:
        if (!has(10)) return 0
        this.asked = true
        // Not only the changes.
        if (!b[1]) this.shown = undefined
        return 10
      case 4:
        return has(8) ? 8 : 0
      case 5:
        if (!has(6)) return 0
        if (this.control) this.source.touch(at(2), at(4), (b[1]! & 1) === 1)
        return 6
      case 6: {
        if (!has(8)) return 0
        // Negative with the extended clipboard.
        const length = Math.abs((at(4) << 16) | at(6) | 0)
        return has(8 + length) ? 8 + length : 0
      }
      default:
        return b.length
    }
  }
}

/** What a recording begins with: the greeting for a browser that says its half in one go. */
export const opening = (p: Picture) => [
  ascii(VERSION),
  Uint8Array.of(1, 1),
  Uint8Array.of(0, 0, 0, 0),
  init(p, 'OTCenter'),
]
