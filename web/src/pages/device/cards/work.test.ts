import { expect, test } from 'vitest'
import type { Entry } from '../../../api/queries'
import type { CardImage, CardWork, Job } from '../../../api/types'
import { en } from '../../../i18n/en'
import {
  cardWork,
  cellsOf,
  doubtsOf,
  factsOf,
  failureOf,
  follow,
  paceOf,
  printedSize,
  type Sample,
  slotOf,
} from './work'

const job = (over: Partial<Job>, work: Partial<CardWork> = {}): Job => ({
  id: 'a',
  kind: 'card_write',
  device_id: 'press',
  reason: 'manual',
  actor: 'ada',
  state: 'failed',
  done: 0,
  total: 0,
  step: '',
  error_kind: null,
  error_text: null,
  result: work,
  created_at: 1,
  finished_at: 2,
  ...over,
})

const image = (over: Partial<CardImage>): CardImage => ({
  id: 'a',
  device_id: 'press',
  at: 1,
  actor: 'ada',
  origin: 'card',
  size: 1000,
  sha256: '',
  unreadable: [],
  card: '',
  kind: 'raw',
  program: '',
  content: null,
  note: '',
  proven_at: null,
  proven_by: null,
  ...over,
})

const model = (cls: string, ...kinds: string[]) =>
  ({ family: { class: cls }, model: { ports: kinds.map((kind) => ({ kind, count: 1, label: '' })) } }) as Entry

test('a card slot is found among the ports, and every single-board computer has one', () => {
  expect(slotOf(model('hmi', 'ethernet', 'sd', 'cf'))).toBe('sd')
  expect(slotOf(model('plc', 'cf'))).toBe('cf')
  expect(slotOf(model('single_board', 'ethernet'))).toBe('micro_sd')
  expect(slotOf(model('plc', 'ethernet'))).toBeUndefined()
  expect(slotOf(undefined)).toBeUndefined()
})

test('a backup or a load is no work with a card, and the reader is shared by all devices', () => {
  const jobs = [
    job({ id: 'b', kind: 'backup', state: 'running', finished_at: null }),
    job({ id: 'l', kind: 'load', state: 'running', finished_at: null }),
    job({ id: 'u', kind: 'card_upload', device_id: 'oven', state: 'running', finished_at: null }),
    job({ id: 'r', kind: 'card_read', device_id: 'oven', state: 'running', finished_at: null }),
  ]
  expect(cardWork(jobs, 'press').running).toBeUndefined()
  expect(cardWork(jobs, 'press').elsewhere?.id).toBe('r')
  expect(cardWork(jobs, 'oven').running?.id).toBe('r')
  expect(cardWork(jobs, 'oven').elsewhere).toBeUndefined()
})

test('a half written card stays a problem until a card was written completely', () => {
  const half = job({ id: 'half', finished_at: 10 }, { touched: true, code: 'card_io' })
  const copy = job({ id: 'copy', kind: 'card_read', state: 'done', finished_at: 20 }, { image: 'x' })
  const whole = job({ id: 'whole', state: 'done', finished_at: 30 }, { touched: true })
  expect(cardWork([copy, half], 'press').trouble?.id).toBe('half')
  expect(cardWork([whole, copy, half], 'press').trouble).toBeUndefined()
})

test('what a person stopped is no trouble, and neither is a copy that was complete', () => {
  const read = { kind: 'card_read' as const }
  expect(cardWork([job(read, { code: 'card_stopped' })], 'press').trouble).toBeUndefined()
  expect(cardWork([job({ ...read, error_text: 'interrupted' }, { image: 'a' })], 'press').trouble).toBeUndefined()
  expect(cardWork([job({ ...read, error_text: 'interrupted' })], 'press').trouble).toBeDefined()
  expect(cardWork([job(read, { code: 'card_defective' })], 'press').trouble).toBeDefined()
})

test('a failure says in what state the card is', () => {
  const text = (over: Partial<Job>, work: Partial<CardWork>) => failureOf(job(over, work)).text
  expect(text({ kind: 'card_read' }, { code: 'card_io' })).toBe('card_copy_undone')
  expect(text({}, { code: 'card_image_damaged' })).toBe('card_untouched')
  expect(text({}, { code: 'card_write_protected' })).toBe('card_untouched')
  expect(text({}, { touched: true, code: 'card_io' })).toBe('card_empty_now')
  // While it is read back the start has been written: the card is not empty.
  expect(text({}, { touched: true, written: true, code: 'card_io' })).toBe('card_unverified')
  expect(text({}, { touched: true, written: true, code: 'card_differs' })).toBe('card_replace')
  expect(text({ error_text: 'interrupted' }, { touched: true })).toBe('card_unseen')
  expect(failureOf(job({}, { code: 'card_stopped' })).why).toBeUndefined()
})

test('a SIMATIC card is named before it is lost, also when the image does not fit the device', () => {
  expect(doubtsOf(null, null, null)).toEqual([])
  expect(doubtsOf('simatic', 'simatic', 'simatic')).toEqual([])
  expect(doubtsOf('simatic', 'simatic', null)).toEqual([])
  expect(doubtsOf(null, null, 'simatic')).toEqual(['card_other_card'])
  expect(doubtsOf('raspberry', null, 'simatic')).toEqual(['card_other_unknown', 'card_other_card'])
  expect(doubtsOf(null, 'simatic', 'simatic')).toEqual(['card_other_expected', 'card_other_card'])
  expect(doubtsOf(null, 'raspberry', null)).toEqual(['card_other_image'])
})

test('every reason of the server has a text', () => {
  const codes =
    'tool_missing tool_failed rights platform not_found refused in_use busy changed write_protected too_small image_damaged image_incomplete differs defective stopped io file writing no_room kind_differs name_mismatch safety_needed device_busy'
  for (const code of codes.split(' ')) expect(en).toHaveProperty(`err_card_${code}`)
  expect(en).toHaveProperty('err_invalid_card_token')
  expect(en).toHaveProperty('err_invalid_card_image')
})

test('what was saved before writing is not the last image of the device', () => {
  const images = [
    image({ id: 'before', at: 9, origin: 'before_write' }),
    image({ id: 'new', at: 8, proven_at: 20 }),
    image({ id: 'old', at: 7, proven_at: 30 }),
  ]
  expect(factsOf(images)).toMatchObject({ last: { id: 'new' }, proven: { id: 'old' } })
  expect(factsOf([])).toEqual({ last: undefined, proven: undefined })
})

test('speed and remaining time come from what was seen', () => {
  const path = [0, 1, 2, 3, 4].map((s): Sample => ({ at: s * 1000, done: s * 20 }))
  expect(paceOf(path, 280, 4500)).toEqual({ speed: 20, left: 10 })
  expect(paceOf(path.slice(0, 2), 280, 1000), 'too early to say').toBeUndefined()
  expect(paceOf(path, 280, 8000)?.speed, 'a card that has stopped answering').toBe(10)
  expect(paceOf([], 280, 0)).toBeUndefined()
  const late = follow(path, { at: 21_500, done: 100 })
  expect(late[0]?.at).toBe(2000)
})

test('the size on the card is the one it was sold with', () => {
  expect(printedSize(15_931_539_456)).toBe('16 GB')
  expect(printedSize(32 << 20)).toBe('32 MB')
  expect(printedSize(600 << 20)).toBeUndefined()
})

test('the map of the card shows where the work is', () => {
  const map = (...x: Parameters<typeof cellsOf>) =>
    cellsOf(...x)
      .map((c) => ({ off: '.', half: '-', on: '#', bad: 'x' })[c])
      .join('')
  expect(map(5, { step: 'read', share: 0.4 })).toBe('##...')
  expect(map(5, { step: 'write', share: 0.5 }), 'the start is written last').toBe('.##..')
  expect(map(5, { step: 'write', share: 0.99 })).toBe('.###.')
  expect(map(5, { step: 'write', share: 1 })).toBe('#####')
  expect(map(5, { step: 'verify', share: 0.4 })).toBe('##---')
  expect(map(5, { step: 'check_image', share: 0.4 })).toBe('.....')
  expect(map(5, { size: 1000, unreadable: [[390, 20]] })).toBe('#xx##')
})
