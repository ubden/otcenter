import { QueryClientProvider, QueryObserver } from '@tanstack/react-query'
import { createElement } from 'react'
import { renderToString } from 'react-dom/server'
import { afterEach, beforeEach, expect, test, vi } from 'vitest'
import { apply } from '../../api/live'
import { queryClient } from '../../api/queries'
import { type Seen, useSeen } from './useSeen'

// The languages ask the browser for its colours.
vi.mock('../../i18n', () => ({ useI18n: () => ({}) }))

const later = (ms: number) => vi.advanceTimersByTimeAsync(ms)
/** Gives the answers to the questions for the events, when a test says so. */
let answers: (() => void)[]
let marks: Seen
let leave: () => void

beforeEach(async () => {
  vi.useFakeTimers()
  vi.stubGlobal('fetch', async () => new Response(null, { status: 204 }))
  answers = []
  const queryFn = () => new Promise<string>((give) => answers.push(() => give('events')))
  leave = new QueryObserver(queryClient, { queryKey: ['events', 'all'], queryFn }).subscribe(() => {})
  answers[0]!()
  await later(1)
  const Page = () => {
    marks = useSeen()
    return null
  }
  renderToString(createElement(QueryClientProvider, { client: queryClient }, createElement(Page)))
})
afterEach(() => {
  leave()
  queryClient.clear()
  vi.unstubAllGlobals()
  vi.useRealTimers()
})

test('the events are asked for once, when the last line has folded away', async () => {
  marks.seen([1])
  await later(200)
  marks.seen([2])
  apply([{ type: 'seen' }])
  await later(200)
  // The first line is gone. An answer would take out the second one, which is still on its way.
  expect(answers.length).toBe(1)
  await later(100)
  expect(answers.length).toBe(2)
})

test('what others mark while the answer is on its way is asked for as well', async () => {
  marks.seen([1])
  await later(300)
  expect(answers.length).toBe(2)
  // The server may have written that answer before.
  apply([{ type: 'seen' }])
  answers[1]!()
  await later(1)
  expect(answers.length).toBe(3)
})

test('after a marking that has failed the events are asked for too', async () => {
  vi.stubGlobal('fetch', async () => new Response('{}', { status: 500 }))
  marks.seen([1])
  apply([{ type: 'seen' }])
  expect(answers.length).toBe(1)
  await later(1)
  expect(answers.length).toBe(2)
})
