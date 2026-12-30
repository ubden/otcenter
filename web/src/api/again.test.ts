import { QueryClient, QueryObserver } from '@tanstack/react-query'
import { expect, test } from 'vitest'
import { askAgain } from './again'

const pause = () => new Promise((done) => setTimeout(done, 5))

/** A list that somebody looks at, whose answers come when the test says so. */
function watched(client: QueryClient, queryKey: string[]) {
  const asked: { give: (x: string[]) => void; fail: () => void }[] = []
  const queryFn = () =>
    new Promise<string[]>((give, no) => {
      asked.push({ give, fail: () => no(new Error('no answer')) })
    })
  const observer = new QueryObserver(client, { queryKey, queryFn, retry: false, staleTime: Infinity })
  return { asked, stop: observer.subscribe(() => {}), data: () => client.getQueryData(queryKey) }
}

test('a first answer that is on its way is not taken for the new one', async () => {
  const client = new QueryClient()
  const events = watched(client, ['events', 'all'])
  const other = watched(client, ['devices'])
  // Two messages, one more question.
  askAgain(client, ['events'])
  askAgain(client, ['events'])
  expect([events.asked.length, other.asked.length]).toEqual([1, 1])
  events.asked[0]!.give(['old'])
  other.asked[0]!.give(['a'])
  await pause()
  expect(events.data()).toEqual(['old'])
  expect([events.asked.length, other.asked.length]).toEqual([2, 1])
  events.asked[1]!.give(['new'])
  await pause()
  expect(events.data()).toEqual(['new'])
  expect(events.asked.length).toBe(2)

  askAgain(client, ['events'])
  expect(events.asked.length).toBe(3)
  events.asked[2]!.give(['newer'])
  await pause()
  expect([events.data(), events.asked.length]).toEqual([['newer'], 3])
  for (const x of [events, other]) x.stop()
  client.clear()
})

test('events that come faster than the answers are shown all the same', async () => {
  const client = new QueryClient()
  const events = watched(client, ['events', 'all'])
  const other = watched(client, ['devices'])
  events.asked[0]!.give(['a'])
  other.asked[0]!.give(['a'])
  await pause()
  for (let i = 0; i < 3; i++) askAgain(client, ['events'])
  expect(events.asked.length).toBe(2)
  events.asked[1]!.give(['b', 'a'])
  await pause()
  // It is shown, and what happened meanwhile is asked for once.
  expect([events.data(), events.asked.length]).toEqual([['b', 'a'], 3])
  // After the connection was gone nobody knows whether that answer still comes.
  askAgain(client)
  expect(events.asked.length).toBe(4)
  events.asked[3]!.give(['c'])
  await pause()
  expect([events.data(), events.asked.length]).toEqual([['c'], 4])

  // Other lists change in themselves, and an old answer would show for a moment what was before.
  for (let i = 0; i < 3; i++) askAgain(client, ['devices'])
  expect(other.asked.length).toBe(5)
  for (const x of [events, other]) x.stop()
  client.clear()
})

test('a list without an answer is not asked for without end', async () => {
  const client = new QueryClient()
  const events = watched(client, ['events'])
  askAgain(client)
  events.asked[0]!.fail()
  await pause()
  expect([events.data(), events.asked.length]).toEqual([undefined, 1])
  events.stop()
  client.clear()
})
