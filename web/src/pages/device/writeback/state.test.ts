import { expect, it } from 'vitest'
import type { Job, WriteBackWork } from '../../../api/types'
import { endOf, troubleOf } from './state'

const job = (finished_at: number | null, work: Partial<WriteBackWork>) =>
  ({ id: String(finished_at), kind: 'restore', device_id: 'd', finished_at, result: work }) as unknown as Job

it('calls a restore good only when the device was read again and is equal', () => {
  expect(endOf(job(1, { end: 'done', check: 'same' })).mark).toBe('ok')
  expect(endOf(job(1, { end: 'done', check: 'different' })).mark).toBe('warning')
  expect(endOf(job(1, { end: 'done', check: 'unread' })).mark).toBe('warning')
  expect(endOf(job(1, { end: 'done', check: 'unclear' })).mark).toBe('unknown')
  expect(endOf(job(1, { end: 'unchanged' })).mark).toBe('warning')
  // A server that was cut off may have left no word at all.
  expect(endOf(job(1, {})).mark).toBe('fault')
})

it('speaks of the last restore only while somebody has to act', () => {
  const lost = job(1000, { end: 'unknown' })
  const good = job(2000, { end: 'done', check: 'same' })
  expect(troubleOf([lost], 5e9)).toBe(lost)
  expect(troubleOf([good, lost], 3000)).toBeUndefined()
  expect(troubleOf([job(null, {}), lost], 3000)).toBe(lost)
  const harmless = job(1000, { end: 'unchanged' })
  expect(troubleOf([harmless], 2000)).toBe(harmless)
  expect(troubleOf([harmless], 1000 + 2 * 86_400_000)).toBeUndefined()
})
