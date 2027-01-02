// Tries a server that was just installed on an empty computer: opens the page, sets it up with
// the demo plant and waits until the virtual devices answer.
//
//   node installer/try.mjs [address]       http://127.0.0.1:8470 when left out
//
// Only for a computer that is thrown away afterwards: it makes an administrator with a password
// that nobody gets to know. A server that is set up already is left as it is.

import { randomBytes } from 'node:crypto'
import { setTimeout as sleep } from 'node:timers/promises'

const at = process.argv[2] ?? 'http://127.0.0.1:8470'
let cookie = ''

async function api(method, path, body) {
  const answer = await fetch(`${at}/api/v1${path}`, {
    method,
    headers: { 'X-OTC': '1', 'Content-Type': 'application/json', cookie },
    body: body && JSON.stringify(body),
  })
  cookie = answer.headers.get('set-cookie')?.split(';')[0] ?? cookie
  const text = await answer.text()
  if (!answer.ok) throw new Error(`${method} ${path}: ${answer.status} ${text}`)
  return text ? JSON.parse(text) : undefined
}

/** Asks until `check` is content, and tells what was there in the end. */
async function until(what, seconds, ask, check) {
  let last
  for (const end = Date.now() + seconds * 1000; Date.now() < end; await sleep(1000)) {
    last = await ask().catch((e) => e)
    if (!(last instanceof Error) && check(last)) return last
  }
  throw new Error(`${what}: not within ${seconds} seconds, the last answer was ${last?.stack ?? JSON.stringify(last)}`)
}

const name = (s) => devices.find((d) => d.id === s.device_id)?.name

const state = await until('the server', 180, () => api('GET', '/state'), (s) => typeof s === 'object')
if (!state.setup_needed) throw new Error('this server is set up already')
const page = await (await fetch(at)).text()
if (!page.includes('<title>OTCenter')) throw new Error('the page is not that of OTCenter')

await api('POST', '/setup', {
  username: 'deneme',
  name: 'Deneme',
  password: randomBytes(18).toString('base64url'),
  plant: 'Deneme',
  areas: ['Hat 1'],
  storage: '',
  demo: true,
})
const devices = await api('GET', '/devices')
if (devices.length < 10) throw new Error(`the demo plant has only ${devices.length} devices`)
// Some of the devices show a warning or are only reachable on purpose.
const answers = (s) => !['unknown', 'offline'].includes(s.condition)
let all = []
await until(
  'the virtual devices',
  120,
  async () => {
    all = await api('GET', '/status')
    return `${all.length} of ${devices.length}, without an answer: ${all
      .filter((s) => !answers(s))
      .map((s) => `${name(s)} (${s.error_text ?? s.condition})`)
      .join(', ')}`
  },
  () => all.length >= devices.length && all.every(answers),
)
for (const s of all) console.log(`${s.condition.padEnd(10)} ${name(s)}`)
console.log(`${all.length} virtual devices answer at ${at}`)
