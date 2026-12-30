import type { Lang } from '../../prefs'
import { type Box, Picture, textWidth } from './picture'

export const [WIDTH, HEIGHT] = [800, 480]

/** The buttons on the screen of the panel, where the virtual panel of the program has them too. */
export const BUTTONS = {
  start: [30, 390, 170, 66],
  stop: [215, 390, 170, 66],
  jog: [400, 390, 170, 66],
  reset: [600, 390, 170, 66],
  slower: [560, 150, 60, 50],
  faster: [710, 150, 60, 50],
} as const satisfies Record<string, Box>

const WORDS = {
  tr: {
    title: 'DOLUM PANELİ',
    jogging: 'ELLE',
    running: 'ÇALIŞIYOR',
    stopped: 'DURDU',
    tank: 'TANK',
    percent: '%#',
    speed: 'HIZ ADET/DK',
    count: 'SAYAÇ',
    start: 'BAŞLAT',
    stop: 'DURDUR',
    jog: 'ELLE',
    reset: 'SIFIRLA',
  },
  en: {
    title: 'FILLING PANEL',
    jogging: 'JOG',
    running: 'RUNNING',
    stopped: 'STOPPED',
    tank: 'TANK',
    percent: '#%',
    speed: 'SPEED PCS/MIN',
    count: 'COUNTER',
    start: 'START',
    stop: 'STOP',
    jog: 'JOG',
    reset: 'RESET',
  },
}

const INK = 0x1b2a36
const BLUE = 0x33566f
const LIQUID = 0x7fa2bc
const LINE = 0x4c5b66
const WHITE = 0xffffff

const inside = ([x, y, w, h]: Box, px: number, py: number) => px >= x && px < x + w && py >= y && py < y + h

/** A filling machine and the panel in front of it. A port of `otc-sim/src/vnc.rs`. */
export class Panel {
  running = true
  /** Runs only while its button is held. */
  jog = false
  speed = 60
  count = 0
  private level = 72
  private due = 0

  /** Lets time pass, in seconds. */
  advance(seconds: number) {
    if (!this.running) return
    const dt = Math.min(seconds, 5)
    const rate = this.speed / 60
    this.due += rate * dt
    this.count += Math.floor(this.due)
    this.due %= 1
    this.level -= dt * rate * 0.6
    if (this.level < 20) this.level = 90
  }

  touch(x: number, y: number, pressed: boolean) {
    const on = (b: keyof typeof BUTTONS) => inside(BUTTONS[b], x, y)
    if (!pressed) this.jog = false
    else if (on('start')) this.running = true
    else if (on('stop')) this.running = false
    else if (on('jog')) this.jog = !this.running
    else if (on('reset')) this.count = 0
    else if (on('slower')) this.speed = Math.max(10, this.speed - 10)
    else if (on('faster')) this.speed = Math.min(240, this.speed + 10)
  }

  picture(lang: Lang): Picture {
    const w = WORDS[lang]
    const p = new Picture(WIDTH, HEIGHT, 0xdce1e5)
    p.rect([0, 0, WIDTH, 52], BLUE)
    p.text(24, 16, w.title, 3, WHITE)
    const [state, lamp] = this.jog
      ? [w.jogging, 0xe0a526]
      : this.running
        ? [w.running, 0x37b24d]
        : [w.stopped, 0x9aa5ad]
    p.text(WIDTH - 60 - textWidth(state, 2), 19, state, 2, WHITE)
    p.disc(WIDTH - 32, 26, 11, WHITE)
    p.disc(WIDTH - 32, 26, 9, lamp)

    this.tank(p, 60, this.level, `${w.tank} 1`, w.percent)
    this.tank(p, 310, 110 - this.level, `${w.tank} 2`, w.percent)
    p.rect([180, 280, 130, 6], LINE)
    p.disc(245, 283, 22, LINE)
    p.disc(245, 283, 19, this.running || this.jog ? 0x37b24d : WHITE)
    for (let i = 0; i < 18; i++) p.rect([239 + i, 274 + (i >> 1), 1, 18 - (i >> 1) * 2], LINE)

    p.text(560, 110, w.speed, 2, INK)
    p.rect([620, 150, 90, 50], WHITE)
    p.frame([560, 150, 210, 50], 2, LINE)
    p.centred([620, 150, 90, 50], String(this.speed), 4, INK)
    p.centred(BUTTONS.slower, '-', 4, INK)
    p.centred(BUTTONS.faster, '+', 4, INK)
    p.text(560, 230, w.count, 2, INK)
    p.rect([560, 262, 210, 50], 0x16232d)
    p.centred([560, 262, 210, 50], String(this.count).padStart(6, '0'), 4, 0x9be7a8)

    this.button(p, BUTTONS.start, w.start, 0x2b8a3e, this.running)
    this.button(p, BUTTONS.stop, w.stop, 0xc92a2a, false)
    this.button(p, BUTTONS.jog, w.jog, 0xb37400, this.jog)
    this.button(p, BUTTONS.reset, w.reset, 0x5c6b76, false)
    return p
  }

  private tank(p: Picture, x: number, level: number, label: string, percent: string) {
    const h = 200
    const fill = Math.trunc((h * Math.max(0, Math.min(100, level))) / 100)
    p.rect([x, 110, 120, h], 0xf6f8f9)
    p.rect([x, 110 + h - fill, 120, fill], LIQUID)
    p.frame([x, 110, 120, h], 3, LINE)
    p.centred([x, 84, 120, 14], label, 2, INK)
    p.centred([x, 326, 120, 14], percent.replace('#', level.toFixed(0)), 2, INK)
  }

  private button(p: Picture, box: Box, label: string, color: number, down: boolean) {
    const [x, y, w] = box
    p.rect(box, down ? INK : color)
    p.frame(box, 2, LINE)
    if (!down) p.rect([x + 2, y + 2, w - 4, 4], WHITE)
    p.centred(box, label, 3, WHITE)
  }
}
