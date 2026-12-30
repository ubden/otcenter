import { MutationObserver, QueryClient } from '@tanstack/react-query'
import { expect, test } from 'vitest'
import { gather } from './gather'
import { fromOthers, MARKING } from './marking'
import type { Event, Live } from './types'

test('who marks events hears of others only when the own lines are gone', async () => {
  const client = new QueryClient()
  const seen: Live = { type: 'seen' }
  const event: Live = { type: 'event', data: { id: 1, kind: 'device.offline' } as Event }
  const stale = (...messages: Live[]) => gather(fromOthers(client, messages)).stale
  expect(stale(seen, seen)).toEqual([['events']])

  let fold = () => {}
  const mark = new MutationObserver(client, {
    mutationKey: MARKING,
    mutationFn: () => new Promise<void>((done) => (fold = done)),
    // Here the list is asked for again, also for what was left out until now.
    onSettled: () => expect(stale(seen)).toEqual([]),
  }).mutate()
  await Promise.resolve()
  expect(stale(seen)).toEqual([])
  // What has just happened cannot wait.
  expect(stale(seen, event)).toEqual([['events']])
  fold()
  await mark
  expect(stale(seen)).toEqual([['events']])
  client.clear()
})
