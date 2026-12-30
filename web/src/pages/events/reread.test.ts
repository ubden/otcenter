import { InfiniteQueryObserver, QueryClient } from '@tanstack/react-query'
import { afterEach, beforeEach, expect, test } from 'vitest'
import { askAgain } from '../../api/again'
import { missed } from '../../api/gaps'
import type { Event, EventPage } from '../../api/types'
import { furtherBack, pagesOf } from '../log/usePages'
import { loaded } from './loaded'
import { NEWS, reread } from './reread'

const SIZE = 200
/** What the server knows, newest first, and what it was asked for. */
let record: Event[] = []
let asked: string[] = []
let most = 2000
let client: QueryClient
let stop: () => void

const event = (id: number, severity: Event['severity'] = 'info', kind = 'device.online'): Event => ({
  id,
  at: id * 60_000,
  device_id: `d${id}`,
  kind,
  severity,
  data: {},
  acknowledged_by: null,
  acknowledged_at: null,
})
const happens = (...list: Event[]) => {
  record = [...list, ...record]
}
/** Somebody at another computer says to have seen it. */
const seen = (id: number) => {
  record = record.map((e) => (e.id === id ? { ...e, acknowledged_by: 'ayse', acknowledged_at: 1 } : e))
}

/** As `event_page` in the store does it. */
const ask = async (limit: number, before?: number): Promise<EventPage> => {
  asked.push(`${limit}${before ? ` before ${before}` : ''}`)
  const events = record.filter((e) => !before || e.id < before).slice(0, limit)
  const waiting = before
    ? []
    : record.filter((e) => e.id < events.at(-1)!.id && e.severity !== 'info' && !e.acknowledged_at)
  return { events, waiting: waiting.slice(0, most), cut: waiting.length > most }
}
const observer = () =>
  new InfiniteQueryObserver(
    client,
    pagesOf(ask, ['events'], SIZE, (p) => p.events, reread),
  )
let page: ReturnType<typeof observer>

const pages = () => page.getCurrentResult().data!.pages
const ids = () => pages().flatMap((p) => p.events.map((e) => e.id))
const settled = async () => {
  do await new Promise((done) => setTimeout(done, 2))
  while (client.isFetching())
}
/** Answers what the news cost. */
const news = async () => {
  asked = []
  askAgain(client, ['events'])
  await settled()
  return asked
}
const whole = () => record.slice(0, ids().length).map((e) => e.id)

beforeEach(async () => {
  record = Array.from({ length: 1000 }, (_, i) =>
    (1000 - i) % 100 ? event(1000 - i) : event(1000 - i, 'fault', 'device.fault'),
  )
  most = 2000
  client = new QueryClient()
  page = observer()
  stop = page.subscribe(() => {})
  await settled()
  await page.fetchNextPage()
  await page.fetchNextPage()
})
afterEach(() => {
  stop()
  client.clear()
})

test('news moves every open page on and costs one short answer', async () => {
  expect(ids().length).toBe(3 * SIZE)
  happens(event(1002), event(1001, 'fault', 'device.offline'))
  expect(await news()).toEqual([`${NEWS}`])
  expect(ids()).toEqual(whole())
  expect(pages().map((p) => p.events.length)).toEqual([SIZE, SIZE, SIZE])
  // What fell out at the end still waits, and is told with what waits from before the pages.
  const { list, oldest } = loaded(pages(), true)
  expect(oldest?.id).toBe(403)
  expect(list.filter((x) => x.open).map((x) => x.event.id)).toEqual([
    1001, 1000, 900, 800, 700, 600, 500, 400, 300, 200, 100,
  ])
})

test('what somebody else has seen is asked for where it stands', async () => {
  seen(600)
  happens(event(1001))
  expect(await news()).toEqual([`${NEWS}`, `${SIZE} before 602`])
  expect(ids()).toEqual(whole())
  const one = pages().flatMap((p) => p.events)
  expect(one.find((e) => e.id === 600)).toEqual(record.find((e) => e.id === 600))
  // In the first page, and in the part that is always asked for.
  seen(900)
  expect(await news()).toEqual([`${NEWS}`, `${SIZE}`])
  seen(1000)
  expect(await news()).toEqual([`${NEWS}`])
  expect(
    pages()[0]!
      .events.filter((e) => e.acknowledged_by)
      .map((e) => e.id),
  ).toEqual([1000, 900])
})

test('more news than a short answer holds brings the pages in full', async () => {
  happens(...Array.from({ length: NEWS + 10 }, (_, i) => event(1060 - i)))
  expect(await news()).toEqual([`${NEWS}`, `${SIZE}`])
  expect(ids()).toEqual(whole())
})

test('after a gap in the messages every page is asked for again', async () => {
  // A deleted device has taken an event along, and nothing said so.
  record = record.filter((e) => e.id !== 650)
  missed()
  expect(await news()).toEqual([`${SIZE}`, `${SIZE} before 801`, `${SIZE} before 600`])
  expect(ids()).toEqual(whole())
  happens(event(1001))
  expect(await news()).toEqual([`${NEWS}`])
})

test('with more that wait than the server names, the unnamed ones are asked for', async () => {
  most = 3
  happens(event(1001))
  // The whole first page names 800, 700 and 600. Whether 500 still waits is open.
  expect(await news()).toEqual([`${NEWS}`, `${SIZE}`, `${SIZE} before 602`])
  expect(ids()).toEqual(whole())
})

test('the beginning of the record stays the beginning', async () => {
  await page.fetchNextPage()
  await page.fetchNextPage()
  expect(page.getCurrentResult().hasNextPage).toBe(true)
  await page.fetchNextPage()
  expect([ids().length, page.getCurrentResult().hasNextPage]).toEqual([1000, false])
  happens(event(1001))
  expect(await news()).toEqual([`${NEWS}`])
  expect([ids().length, page.getCurrentResult().hasNextPage]).toEqual([1001, false])
  expect(ids()).toEqual(whole())
})

test('news does not break off an older page that somebody waits for', async () => {
  const older = page.fetchNextPage()
  happens(event(1001))
  await news()
  await older
  await settled()
  expect(ids().length).toBe(4 * SIZE)
  expect(ids()).toEqual(whole())
})

test('news on its way is not lost when somebody asks for an older page', async () => {
  happens(event(1001, 'fault', 'device.offline'))
  askAgain(client, ['events'])
  await furtherBack(client, ['events', 'pages'], () => page.fetchNextPage())
  await settled()
  expect(ids().length).toBe(4 * SIZE)
  expect(ids()).toEqual(whole())
})
