import { expect, test } from 'vitest'
import type { DataTrial, DataWay, Family, Model } from '../../../api/types'
import {
  along,
  choices,
  connectionOf,
  firstInput,
  handsOut,
  helpOf,
  inputOf,
  shownGaps,
  sortedGaps,
  stateOf,
  verdictOf,
  wordsOf,
} from './state'

const way = (c: Partial<DataWay> = {}): DataWay => ({
  driver: 'hmi-ftp',
  port: 2121,
  options: { panel: 'dop100' },
  username: 'okur',
  has_password: true,
  enabled: true,
  every_hours: 24,
  keep_days: 365,
  recipe_words: ['reçete'],
  log_events: false,
  due_at: 2000,
  tried_at: 1000,
  done_at: 1000,
  failures: 0,
  error_code: null,
  error_text: null,
  gaps: [],
  ...c,
})

test('the state says whether somebody has to act', () => {
  expect(stateOf(way(), undefined)).toBe('fine')
  expect(stateOf(way({ gaps: [{ reason: 'later', count: 2, files: [] }] }), undefined)).toBe('partly')
  expect(stateOf(way({ gaps: [{ reason: 'unknown', count: 2, files: [] }] }), undefined)).toBe('fine')
  expect(stateOf(way({ error_code: 'device_timeout', failures: 1 }), undefined)).toBe('again')
  expect(stateOf(way({ error_code: 'device_auth', failures: 1, due_at: null }), undefined)).toBe('person')
  expect(stateOf(way({ enabled: false, error_code: 'device_auth' }), undefined)).toBe('off')
  expect(stateOf(way({ tried_at: null, done_at: null }), undefined)).toBe('waits')
  // The connection was changed after a failure.
  expect(stateOf(way({ tried_at: 1500 }), undefined)).toBe('waits')
  expect(stateOf(way({ error_code: 'device_auth' }), { state: 'running' })).toBe('running')
  expect(stateOf(way(), { state: 'queued' })).toBe('queued')
})

test('there is help for what a person can do something about', () => {
  expect(helpOf('device_auth')).toBe('auth')
  expect(helpOf('data_no_room')).toBeUndefined()
  expect(helpOf(null)).toBeUndefined()
})

test('gaps begin with those that need a person', () => {
  const gap = (reason: 'later' | 'refused' | 'slow' | 'unknown') => ({ reason, count: 1, files: [] })
  expect(sortedGaps([gap('unknown'), gap('later'), gap('slow'), gap('refused')]).map((g) => g.reason)).toEqual([
    'refused',
    'slow',
    'later',
    'unknown',
  ])
})

test('after a failure only those files are shown that may have caused it', () => {
  const gaps = (['later', 'slow', 'broken'] as const).map((reason) => ({ reason, count: 1, files: ['a'] }))
  const shown = (error_code: string | null) => shownGaps(way({ error_code, gaps })).map((g) => g.reason)
  expect(shown(null)).toEqual(['later', 'slow', 'broken'])
  expect(shown('device_io')).toEqual(['slow', 'broken'])
  // These are from an earlier round and have nothing to do with a password.
  expect(shown('device_auth')).toEqual([])
})

test('the form starts with the usual answers and never shows the stored password', () => {
  expect(firstInput('weintek')).toMatchObject({ options: { panel: 'weintek' }, every_hours: 24, enabled: true })
  expect(firstInput(null).options).toEqual({})
  expect(inputOf(way()).password).toBeNull()
  expect(inputOf(way({ has_password: false })).password).toBe('')
})

test('only another connection makes a trial worthless', () => {
  const f = inputOf(way())
  expect(connectionOf({ ...f, every_hours: 1, keep_days: null, username: 'okur ' })).toBe(connectionOf(f))
  expect(connectionOf({ ...f, port: 21 })).not.toBe(connectionOf(f))
  expect(connectionOf({ ...f, password: 'x' })).not.toBe(connectionOf(f))
})

test('words are taken as they are typed', () => {
  expect(wordsOf(' reçete, tarif;\nformül,, reçete')).toEqual(['reçete', 'tarif', 'formül'])
  expect(wordsOf(' ')).toEqual([])
})

test('files at which the connection broke are told among the first', () => {
  const gaps = (['later', 'broken', 'unknown', 'refused'] as const).map((reason) => ({ reason, count: 1, files: [] }))
  expect(sortedGaps(gaps).map((g) => g.reason)).toEqual(['refused', 'broken', 'later', 'unknown'])
})

test('a trial without recipes is not simply good', () => {
  const trial = (recipes: number, logs: number) => ({ recipes, logs }) as DataTrial
  expect([trial(2, 0), trial(0, 5), trial(0, 0)].map(verdictOf)).toEqual(['good', 'no_recipes', 'nothing'])
})

test('a pace that is not among the usual ones can still be seen', () => {
  expect(choices([1, 24], 8)).toEqual([1, 8, 24])
  expect(choices([1, 24], 24)).toEqual([1, 24])
  expect(choices([30, 365], null)).toEqual([30, 365])
})

test('the library only promises what its documents say', () => {
  const model = (...kinds: string[]) => ({ ports: kinds.map((kind) => ({ kind, count: 1 })) }) as unknown as Model
  const family = (id: string, ftp: boolean, ...models: Model[]) =>
    ({ id, protocols: ftp ? [{ name: 'FTP', port: 21 }] : [], models }) as unknown as Family
  const [wired, bare] = [model('ethernet'), model('rs485')]
  expect(handsOut(family('weintek.cmt-x', true, wired), wired)).toBeTruthy()
  expect(handsOut(family('weintek.cmt-ctrl', false, wired), wired)).toBeUndefined()
  // Of this series only some types have a network.
  expect(handsOut(family('delta.dop-103', true, wired, bare), bare)).toBeUndefined()
  // Of this one the library does not know the sockets.
  expect(handsOut(family('weintek.emt', true, bare), bare)).toBeTruthy()
  expect(handsOut(family('mitsubishi.got1000', true, wired), wired)).toBeUndefined()
})

test('a moment has its place on the line', () => {
  expect([along(5, 0, 10), along(-1, 0, 10), along(3, 3, 3)]).toEqual([0.5, 0, 0])
})
