import { expect, test } from 'vitest'
import type { CopyTarget, Job } from '../../api/types'
import { en } from '../../i18n/en'
import { tr } from '../../i18n/tr'
import {
  freshInput,
  helpOf,
  isTight,
  isTroubled,
  isUnchecked,
  jobOf,
  KINDS,
  kindOf,
  markOf,
  placeKey,
  STEPS,
  settled,
  summaryOf,
  trialLines,
} from './state'

const GB = 1 << 30
const target = (more: Partial<CopyTarget> = {}): CopyTarget => ({
  id: 'a',
  name: 'NAS',
  kind: 'nas',
  path: '\\\\nas\\yedek',
  username: '',
  has_password: false,
  images: false,
  screens: false,
  daily_at: 150,
  enabled: true,
  state: 'ok',
  same_disk: false,
  free: 400 * GB,
  total: 900 * GB,
  tried_at: 1,
  done_at: 1,
  wait_until: 0,
  failures: 0,
  error_code: null,
  error_text: null,
  files: 3,
  bytes: GB,
  checked_at: null,
  oldest_check: null,
  check_error_code: null,
  check_error_text: null,
  check_wait_until: 0,
  damaged: 0,
  repaired: 0,
  lost: 0,
  versions: 3,
  versions_open: 0,
  ...more,
})
const failing = { state: 'failing', error_code: 'copy_unreachable' } as const

test('the drawing follows what was chosen, or the path when nobody has chosen', () => {
  expect(kindOf({ kind: 'computer', path: '\\\\pc\\x' })).toBe('computer')
  expect(kindOf({ kind: 'folder', path: '\\\\nas\\x' })).toBe('nas')
  expect(kindOf({ kind: 'folder', path: 'E:\\x' })).toBe('disk')
})

test('the first page tells the worst first', () => {
  const key = (...list: CopyTarget[]) => summaryOf(list).key
  expect(key()).toBe('copy_line_none')
  expect(key(target())).toBe('copy_line_all')
  expect(key(target({ enabled: false, state: 'off' }))).toBe('copy_line_off')
  expect(key(target({ state: 'new', done_at: null, versions_open: 3 }))).toBe('copy_line_new')
  expect(summaryOf([target({ state: 'waiting', versions_open: 2 })])).toMatchObject({
    mark: 'unknown',
    key: 'copy_line_wait',
    values: { n: 2 },
  })
  expect(key(target({ same_disk: true }))).toBe('copy_line_same')
  // One place that holds everything is enough, but the other one is not forgotten.
  expect(key(target(), target({ ...failing, versions_open: 5 }))).toBe('copy_line_bad')
  expect(key(target({ ...failing, versions_open: 5 }))).toBe('copy_line_stuck')
  expect(key(target(), target({ lost: 1, ...failing }))).toBe('copy_line_lost')
  expect(key(target({ same_disk: true }), target())).toBe('copy_line_all')
  expect(key(target({ same_disk: true }), target({ state: 'waiting', versions_open: 2 }))).toBe('copy_line_wait')
})

test('a copy that a person stopped is no failure', () => {
  expect(markOf(target({ state: 'failing', error_code: 'copy_stopped' }))).toBe('none')
  expect(markOf(target(failing))).toBe('warning')
  expect(markOf(target({ state: 'waiting' }))).toBe('ok')
})

test('trouble with the check is not told as trouble with the copies', () => {
  const locked = target({ check_error_code: 'copy_locked' })
  expect([markOf(locked), isTroubled(locked), isUnchecked(locked)]).toEqual(['warning', false, true])
  expect(summaryOf([locked])).toMatchObject({ mark: 'warning', key: 'copy_line_check', values: { way: 'NAS' } })
  // What keeps the copies away as well is told there, and only once.
  const away = target({ ...failing, check_error_code: 'copy_unreachable' })
  expect([isUnchecked(away), isUnchecked({ ...away, check_error_code: 'copy_locked' })]).toEqual([false, true])
  expect(summaryOf([away]).key).toBe('copy_line_bad')
  expect(isUnchecked(target({ state: 'off', check_error_code: 'copy_locked' }))).toBe(false)
  expect(helpOf(target(), 'copy_denied')).toBe('copy_help_denied')
})

test('the running work is found by its target', () => {
  const job = (kind: string, id: string, finished_at: number | null) =>
    ({ id: kind, kind, finished_at, result: { target: id } }) as unknown as Job
  const jobs = [job('backup', 'a', null), job('copy', 'a', 5), job('copy', 'b', null), job('copy_check', 'a', null)]
  expect(jobOf(jobs, 'a')?.kind).toBe('copy_check')
  expect(jobOf(jobs, 'c')).toBeUndefined()
})

test('the lines of a trial show what is known, what runs and what is still to come', () => {
  const is = (...x: Parameters<typeof trialLines>) => trialLines(...x).map((l) => l.is)
  expect(is([], true)).toEqual(['runs', 'waits', 'waits', 'waits'])
  const open = [{ step: 'open' }, { step: 'apart', same_disk: false }] as const
  expect(is([...open], true)).toEqual(['done', 'done', 'runs', 'waits'])
  expect(is([...open, { step: 'failed', code: 'copy_denied', detail: '' }], false)).toEqual([
    'done',
    'done',
    'failed',
    'waits',
  ])
})

test('a disk of this computer goes without an account', () => {
  const typed = { ...freshInput(), path: ' E:\\yedek ', username: 'otc', password: 'x' }
  expect(settled(typed)).toMatchObject({ path: 'E:\\yedek', username: '', password: '' })
  const share = { ...typed, path: '\\\\nas\\yedek' }
  expect(settled(share).username).toBe('otc')
  // Another name or time needs no new trial, another user does.
  expect(placeKey({ ...share, name: 'x', daily_at: 5 })).toBe(placeKey(share))
  expect(placeKey({ ...share, username: 'y' })).not.toBe(placeKey(share))
})

test('little space is told before it is used up', () => {
  expect(isTight(target())).toBe(false)
  expect(isTight(target({ free: 20 * GB }))).toBe(true)
  expect(isTight(target({ free: null, total: null }))).toBe(false)
})

test('every word that is put together exists in both languages', () => {
  const keys = [
    ...['ok', 'waiting', 'new', 'failing', 'late', 'off'].map((s) => `copy_s_${s}`),
    ...STEPS.map((s) => `copy_step_${s}`),
    ...KINDS.map((k) => helpOf(target({ ...failing, kind: k }))!),
  ]
  for (const k of keys) {
    expect(tr, k).toHaveProperty(k)
    expect(en, k).toHaveProperty(k)
  }
})
