import { expect, test, vi } from 'vitest'
import type { Device, Job } from '../api/types'
import * as recorded from './recorded'
import { demo } from './testing'

vi.mock('./recorded', { spy: true })
vi.setConfig({ testTimeout: 30_000 })

/** What a browser says about a file of the page that did not come. */
const lost = () => new TypeError('Failed to fetch dynamically imported module')

async function cpu() {
  const it = await demo()
  const devices = await it.ask<Device[]>('GET', '/devices')
  return { ...it, id: devices.find((d) => d.name === 'Dolum PLC')!.id }
}

test('a history that did not come is fetched when somebody asks again', async () => {
  const { ask, id } = await cpu()
  vi.mocked(recorded.program).mockRejectedValueOnce(lost())
  await expect(ask('GET', `/devices/${id}/versions`)).rejects.toThrow('Failed to fetch')
  expect(await ask<unknown[]>('GET', `/devices/${id}/versions`)).not.toHaveLength(0)
})

test('a backup without its file ends, and the next one works', async () => {
  const { ask, told, id } = await cpu()
  const ended = async () => {
    const { id: job } = await ask<Job>('POST', `/devices/${id}/backup`, { note: '' })
    const last = () => told.flatMap((m) => (m.type === 'job' && m.data.id === job ? [m.data] : [])).at(-1)
    await vi.waitUntil(() => last()?.finished_at, { timeout: 20_000 })
    return last()
  }
  vi.mocked(recorded.program).mockRejectedValueOnce(lost())
  expect(await ended()).toMatchObject({ state: 'failed', error_kind: 'io' })
  expect(await ended()).toMatchObject({ state: 'done', error_kind: null })
})
