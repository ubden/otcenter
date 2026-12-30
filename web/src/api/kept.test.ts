import { expect, test } from 'vitest'
import { kept, keptJobs, keptStates } from './kept'
import type { DeviceStatus, Job } from './types'

const state = (device_id: string, checked_at: number, condition = 'ok') =>
  ({ device_id, checked_at, condition }) as DeviceStatus
const live = (...list: DeviceStatus[]) => new Map(list.map((s) => [s.device_id, s]))
const job = (id: string, finished_at: number | null, step = '') => ({ id, finished_at, step }) as Job

/** An answer that comes when the test says so. */
function answer<T>() {
  let give = (_: T) => {}
  const promise = new Promise<T>((done) => {
    give = done
  })
  return { ask: () => promise, give }
}

test('what came live while the list was on its way stays when it is newer', async () => {
  const { ask, give } = answer<DeviceStatus[]>()
  const list = keptStates.load(ask)
  const before = [state('a', 1), state('b', 1)]
  expect(keptStates.hear(before, live(state('a', 5, 'fault')))).toEqual([state('a', 5, 'fault'), state('b', 1)])
  keptStates.hear(before, live(state('b', 3)))
  // The server had written down b once more, and a not yet.
  give([state('a', 4), state('b', 6, 'warning')])
  expect(await list).toEqual([state('a', 5, 'fault'), state('b', 6, 'warning')])
})

test('a live message makes no list, and is not lost when the first one comes', async () => {
  expect(keptStates.hear(undefined, live(state('a', 5)))).toBeUndefined()
  const { ask, give } = answer<DeviceStatus[]>()
  const list = keptStates.load(ask)
  expect(keptStates.hear(undefined, live(state('a', 9, 'fault'), state('new', 9)))).toBeUndefined()
  give([state('a', 4), state('b', 4)])
  expect(await list).toEqual([state('a', 9, 'fault'), state('b', 4), state('new', 9)])
})

test('of the same check the list is right: the server may have forgotten its findings since', async () => {
  const { ask, give } = answer<DeviceStatus[]>()
  const list = keptStates.load(ask)
  keptStates.hear([], live(state('a', 5, 'fault')))
  give([state('a', 5, 'unknown')])
  expect(await list).toEqual([state('a', 5, 'unknown')])
})

test('what came live before the list was asked for says nothing about it', async () => {
  keptStates.hear([state('a', 1)], live(state('a', 9)))
  // The clock of the server was put back.
  expect(await keptStates.load(async () => [state('a', 3)])).toEqual([state('a', 3)])
  await expect(keptStates.load(() => Promise.reject(new Error('no answer')))).rejects.toThrow()
  keptStates.hear([], live(state('a', 9)))
  expect(await keptStates.load(async () => [])).toEqual([])
})

test('two loads at the same time both know what came live', async () => {
  const [one, two] = [answer<DeviceStatus[]>(), answer<DeviceStatus[]>()]
  const lists = [keptStates.load(one.ask), keptStates.load(two.ask)]
  keptStates.hear([], live(state('a', 5)))
  one.give([state('a', 1)])
  expect(await lists[0]).toEqual([state('a', 5)])
  two.give([state('a', 2)])
  expect(await lists[1]).toEqual([state('a', 5)])
})

test('a job that has ended does not run again', async () => {
  const { ask, give } = answer<Job[]>()
  const list = keptJobs.load(ask)
  keptJobs.hear([], new Map(['1', '2', '3', '4'].map((id) => [id, job(id, id === '1' ? 9 : null, 'live')])))
  give([job('3', null, 'old'), job('2', 7, 'old'), job('1', null, 'old')])
  expect((await list).map((j) => `${j.id} ${j.finished_at} ${j.step}`)).toEqual([
    '4 null live',
    '3 null live',
    '2 7 old',
    '1 9 live',
  ])
})

test('an order adds its job once and never in place of what is known', async () => {
  expect(keptJobs.add([job('1', 9)], job('1', null))).toEqual([job('1', 9)])
  expect(keptJobs.add([job('1', 9)], job('2', null))).toEqual([job('2', null), job('1', 9)])
  expect(keptJobs.add(undefined, job('1', null))).toBeUndefined()

  const { ask, give } = answer<Job[]>()
  const list = keptJobs.load(ask)
  keptJobs.hear(undefined, new Map([['1', job('1', 9)]]))
  keptJobs.add(undefined, job('1', null))
  // Ordered after the server had written the list down.
  keptJobs.add(undefined, job('2', null))
  give([])
  expect((await list).map((j) => `${j.id} ${j.finished_at}`)).toEqual(['2 null', '1 9'])
})

test('the order of a list is that of the list', async () => {
  const letters = kept<string>(
    (x) => x[0]!,
    () => true,
  )
  const { ask, give } = answer<string[]>()
  const list = letters.load(ask)
  letters.hear([], new Map([['b', 'b2']]))
  give(['a', 'b', 'c'])
  expect(await list).toEqual(['a', 'b2', 'c'])
})
