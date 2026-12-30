import { expect, test } from 'vitest'
import type { Update } from '../../api/types'
import { endOf, isOdd, lookOf, notesOf, shareOf } from './release'

const NOW = 1_800_000_000_000
const HOUR = 3_600_000

const update = (x: Partial<Update> = {}): Update => ({
  can_check: true,
  can_install: 'yes',
  checks: true,
  installs: false,
  install_at: '03:30',
  checked_at: NOW - HOUR,
  nothing_yet: false,
  failed: null,
  found: null,
  state: 'idle',
  done: 0,
  total: 0,
  waits_for: [],
  last: null,
  ...x,
})
const found = { version: '0.2.0', released: '2027-01-15', page: '', notes: { tr: [], en: [] }, size: 1 }
const last = { from: '0.1.0', to: '0.2.0', at: NOW - HOUR, ok: false, code: 'update_not_installed' }
const look = (x: Partial<Update>, runs = '0.1.0') => lookOf(update(x), runs, NOW)

test('"up to date" is only said while GitHub has answered lately', () => {
  expect(look({})).toBe('current')
  expect(look({ failed: { code: 'update_unreachable', at: NOW } })).toBe('current')
  expect(look({ checked_at: NOW - 80 * HOUR })).toBe('old')
  expect(look({ failed: { code: 'update_signature', at: NOW } })).toBe('old')
  expect(look({ checked_at: null })).toBe('never')
  expect(look({ checked_at: null, can_check: false })).toBe('nowhere')
  // Nothing to compare with
  expect(look({ nothing_yet: true })).toBe('none')
  // The clock of the server may go ahead of that of this computer.
  expect(look({ checked_at: NOW + HOUR })).toBe('current')
})

test('what is going on comes before what was found, and that before all else', () => {
  for (const state of ['downloading', 'waiting', 'installing'] as const) expect(look({ state, found })).toBe(state)
  expect(look({ found })).toBe('found')
  expect(look({ found, state: 'ready' })).toBe('found')
  // Looking again does not take away what is known.
  expect(look({ found, state: 'checking' })).toBe('found')
  expect(look({ state: 'checking' })).toBe('current')
  expect(look({ found, checked_at: NOW - 900 * HOUR })).toBe('found')
})

test('a new version is told for a day, and only while it is the one that runs', () => {
  const done = { ...last, ok: true, code: null }
  expect(look({ last: done }, '0.2.0')).toBe('updated')
  expect(look({ last: done }, '0.3.0')).toBe('current')
  expect(look({ last: { ...done, at: NOW - 30 * HOUR } }, '0.2.0')).toBe('current')
  expect(look({ last: done, found: { ...found, version: '0.3.0' } }, '0.2.0')).toBe('found')
})

test('an installation that did not work is told as long as the same version is offered', () => {
  const end = (code: string, x: Partial<Update> = {}, runs = '0.1.0') =>
    endOf(update({ found, last: { ...last, code }, ...x }), runs)
  expect(end('update_stopped')).toBe('stopped')
  expect(end('update_unreachable')).toBe('passing')
  expect(end('update_waited')).toBe('passing')
  expect(end('update_helper')).toBe('passing')
  expect(end('update_helper_gone')).toBe('failed')
  expect(end('update_not_installed')).toBe('failed')
  expect(end('update_file')).toBe('failed')
  // A word that this page does not know yet is better told than hidden.
  expect(end('update_something_new')).toBe('failed')
  expect(end('update_file', { found: { ...found, version: '0.2.1' } })).toBeUndefined()
  expect(end('update_file', {}, '0.2.0')).toBeUndefined()
  expect(end('update_file', { last: { ...last, ok: true, code: null } })).toBeUndefined()
  expect(end('update_file', { last: null })).toBeUndefined()
})

test('no way to GitHub is usual, a release that is not right is not', () => {
  expect(isOdd('update_unreachable')).toBe(false)
  expect(isOdd('update_signature')).toBe(true)
})

test('the share stays between nothing and all', () => {
  expect(shareOf({ done: 0, total: 0 })).toBe(0)
  expect(shareOf({ done: 5, total: 20 })).toBe(0.25)
  expect(shareOf({ done: 30, total: 20 })).toBe(1)
})

test('what is new comes in the own language, or in the other one when that is all there is', () => {
  expect(notesOf({ tr: ['a'], en: ['b'] }, 'tr')).toEqual({ lang: 'tr', list: ['a'] })
  expect(notesOf({ tr: ['a'], en: [] }, 'en')).toEqual({ lang: 'tr', list: ['a'] })
  expect(notesOf({ tr: [], en: [] }, 'en').list).toEqual([])
})
