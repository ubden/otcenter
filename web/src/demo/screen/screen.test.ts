import { expect, test } from 'vitest'
import type { ScreenMessage, ScreenSession } from '../../api/types'
import { PageSocket } from '../socket'
import { demo } from '../testing'
import { film } from './film'
import { BUTTONS, Panel } from './panel'
import { differences, Rfb } from './rfb'

const ascii = (s: string) => Uint8Array.from(s, (c) => c.charCodeAt(0))
const size = (list: Uint8Array[]) => list.reduce((n, d) => n + d.length, 0)

/** What noVNC says before the first picture. */
const GREETING = [ascii('RFB 003.008\n'), Uint8Array.of(1), Uint8Array.of(1)]
const PIXELS = Uint8Array.from([0, 0, 0, 0, 32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 0, 8, 16, 0, 0, 0])
const ask = (changes: number) => Uint8Array.from([3, changes, 0, 0, 0, 0, 3, 32, 1, 224])
const pointer = (x: number, y: number, down: number) => Uint8Array.from([5, down, x >> 8, x & 255, y >> 8, y & 255])

function session(control: boolean) {
  const panel = new Panel()
  const heard: Uint8Array[] = []
  const source = { picture: () => panel.picture('tr'), touch: panel.touch.bind(panel) }
  const rfb = new Rfb(source, (d) => heard.push(d), control)
  rfb.begin()
  return { panel, heard, rfb }
}

test('the greeting is the one of version 3.8 without a password', () => {
  const { heard, rfb } = session(true)
  for (const part of GREETING) rfb.take(part)
  expect(heard.map((d) => d.length).slice(0, 3)).toEqual([12, 2, 4])
  const init = heard[3]!
  expect([(init[0]! << 8) | init[1]!, (init[2]! << 8) | init[3]!, init[4]]).toEqual([800, 480, 32])
  expect(new TextDecoder().decode(init.slice(24))).toBe('OTCenter')
})

test('the greeting may come in any pieces', () => {
  const { heard, rfb } = session(true)
  for (const b of [...GREETING.flatMap((p) => [...p]), ...PIXELS, ...ask(0)]) rfb.take(Uint8Array.of(b))
  rfb.tick()
  // One picture of 800 by 480 in strips of 16 lines.
  expect(heard.at(-1)!.length).toBe(4 + 30 * 12 + 800 * 480 * 4)
})

test('later only the changes are sent, and only to somebody who asks', () => {
  const { panel, heard, rfb } = session(true)
  for (const part of [...GREETING, PIXELS, ask(0)]) rfb.take(part)
  rfb.tick()
  const n = heard.length
  panel.advance(2)
  rfb.tick()
  expect(heard).toHaveLength(n)
  rfb.take(ask(1))
  rfb.tick()
  expect(heard).toHaveLength(n + 1)
  expect(heard.at(-1)!.length).toBeLessThan(800 * 480)
})

test('a touch reaches the machine only with control', () => {
  const [x, y] = BUTTONS.stop
  for (const control of [true, false]) {
    const { panel, rfb } = session(control)
    for (const part of [...GREETING, pointer(x + 5, y + 5, 1), pointer(x + 5, y + 5, 0)]) rfb.take(part)
    expect(panel.running).toBe(!control)
  }
})

test('a picture that stays the same costs nothing', () => {
  const p = new Panel().picture('en')
  expect(differences(p, new Panel().picture('en'))).toEqual([])
  expect(differences(undefined, p)).toHaveLength(30)
})

test('a recorded session can be drawn again', () => {
  const pieces = [...film(4000, 'tr')]
  expect(pieces[0]!.data.length).toBe(12)
  expect(pieces.at(-1)!.at).toBeLessThanOrEqual(4000)
  expect(pieces.length).toBeGreaterThan(10)
})

/** Opens an address as the interface does and collects what comes. */
function open(it: Awaited<ReturnType<typeof demo>>, path: string, first: string | Uint8Array) {
  const url = new URL(path, 'ws://demo')
  const socket = new PageSocket(url.href, it.server.socket(url.pathname, url.searchParams))
  socket.binaryType = 'arraybuffer'
  const words: ScreenMessage[] = []
  const bytes: Uint8Array[] = []
  let code = 0
  socket.onopen = () => socket.send(first as string)
  socket.onmessage = (e) =>
    typeof e.data === 'string' ? words.push(JSON.parse(e.data)) : bytes.push(new Uint8Array(e.data))
  socket.onclose = (e) => {
    code = e.code
  }
  return { socket, words, bytes, code: () => code }
}
const until = async (is: () => boolean) => {
  for (let i = 0; !is() && i < 100; i++) await new Promise((done) => setTimeout(done, 40))
  expect(is()).toBe(true)
}

test('the screen of the panel opens, is recorded and can be played again', async () => {
  const it = await demo()
  const panel = it.server.world.devices.find((d) => d.name === 'Dolum paneli')!
  const s = open(it, `/devices/${panel.id}/screen/live`, JSON.stringify({ control: true, reason: 'Deneme' }))
  await until(() => s.words.some((m) => m.type === 'open') && size(s.bytes) >= 12)
  for (const part of [...GREETING, PIXELS, ask(0)]) s.socket.send(part)
  await until(() => size(s.bytes) > 800 * 480 * 4)
  s.socket.close()
  await until(() => s.code() === 1000)

  const { sessions } = await it.ask<{ sessions: ScreenSession[] }>('GET', `/devices/${panel.id}/screen`)
  expect(sessions[0]).toMatchObject({ control: true, reason: 'Deneme', ending: 'left' })
  expect(sessions[0]!.recording).toBeGreaterThan(0)
  for (const { id } of sessions.filter((x) => x.recording)) {
    const again = open(it, `/screens/${id}/replay?speed=1000`, ascii('RFB 003.008\n\x01\x01'))
    await until(() => again.code() === 4001)
    expect(size(again.bytes)).toBeGreaterThan(800 * 480 * 4)
  }
}, 30_000)

test('other devices refuse their screen with a sentence', async () => {
  const it = await demo()
  const cpu = it.server.world.devices.find((d) => d.name === 'Dolum PLC')!
  const s = open(it, `/devices/${cpu.id}/screen/live`, JSON.stringify({ control: false, reason: '' }))
  await until(() => s.code() === 1000)
  expect(s.words).toEqual([{ type: 'denied', code: 'demo_only' }])
})
