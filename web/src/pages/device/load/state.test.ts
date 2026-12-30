import { expect, test } from 'vitest'
import { isInTheFile } from '../../../api/doubts'
import type { Job, LoadLook, LoadProgram, LoadWork } from '../../../api/types'
import { chipName, halvesOf, revisionsOf, stepOf, stepsOf, troubleOf, workOf } from './state'

const job = (change: Partial<Job>, work: Partial<LoadWork> = {}): Job => ({
  id: 'j',
  kind: 'load',
  device_id: 'd',
  actor: 'ayse',
  state: 'running',
  step: 'fetching',
  done: 0,
  total: 100,
  reason: 'manual',
  error_kind: null,
  error_text: null,
  created_at: 0,
  finished_at: null,
  result: work,
  ...change,
})
const ended = (work: Partial<LoadWork>, at = 1) =>
  job({ state: work.end === 'done' ? 'done' : 'failed', finished_at: at }, work)

const look = (...codes: string[]): LoadLook => ({
  program: null,
  board: { chip: 'esp32', revision: 301, elf: 'aa' } as LoadLook['board'],
  running: null,
  can_return: true,
  doubts: codes.map((code) => ({ code, detail: '' })),
})

test('a program is only offered until its first byte is on the way', () => {
  expect(stepOf(job({}))).toBe('offered')
  expect(stepOf(job({ done: 1 }))).toBe('fetching')
  expect(stepOf(job({ step: 'ready' }))).toBe('ready')
  expect(stepOf(job({ step: '' }))).toBe('offered')
})

test('a board without a way back has nothing to confirm', () => {
  expect(stepsOf(workOf(job({}, { can_return: false })))).not.toContain('confirming')
  expect(stepsOf(workOf(job({}, { can_return: true })))).toContain('confirming')
})

test('the old program is only given up where it is lost', () => {
  expect(halvesOf(undefined, look())).toEqual(['runs', 'free'])
  expect(halvesOf(job({ step: 'ready' }))).toEqual(['runs', 'ready'])
  expect(halvesOf(job({ step: 'restarting' }, { can_return: true }))).toEqual(['kept', 'starting'])
  expect(halvesOf(job({ step: 'restarting' }, { can_return: false }))).toEqual(['gone', 'starting'])
  expect(halvesOf(ended({ end: 'returned' }))).toEqual(['runs', 'dropped'])
})

test('nothing is announced while something is in the way', () => {
  expect(halvesOf(undefined)).toEqual(['unknown', 'history'])
  expect(halvesOf(undefined, look('load_chip'))).toEqual(['runs', 'history'])
  expect(halvesOf(undefined, { ...look('unreachable'), board: null })).toEqual(['unknown', 'history'])
})

test('an end that nobody saw says nothing about either program', () => {
  expect(halvesOf(ended({ end: 'unknown' }))).toEqual(['unknown', 'unknown'])
  expect(halvesOf(ended({ end: null }))).toEqual(['unknown', 'unknown'])
})

test('only the last load of a board can still be a trouble', () => {
  const failed = ended({ end: 'returned', code: 'load_returned' }, 5)
  expect(troubleOf([failed, ended({ end: 'done' }, 3)], null, 10)).toBe(failed)
  expect(troubleOf([failed, ended({ end: 'done' }, 9)], null, 10)).toBeUndefined()
  expect(troubleOf([ended({ end: 'unchanged', code: 'load_stopped' })], null, 10)).toBeUndefined()
})

test('a load that changed nothing is news for a day, one that went back stays', () => {
  const later = 2 * 86_400_000
  const refused = ended({ end: 'unchanged', code: 'load_refused' })
  expect(troubleOf([refused], null, 10)).toBe(refused)
  expect(troubleOf([refused], null, later)).toBeUndefined()
  const back = ended({ end: 'returned' })
  expect(troubleOf([back], null, later)).toBe(back)
})

test('a board that answers again settles an unknown end', () => {
  const lost = ended({ end: 'unknown' })
  const running = { version: null, number: null, elf: null, at: 2 }
  expect(troubleOf([lost], running, 10)).toBe(lost)
  expect(troubleOf([lost], { ...running, elf: 'ab' }, 10)).toBeUndefined()
})

test('a program that may still start is not forgotten while the old one runs', () => {
  const waiting = ended({ end: 'unknown', code: 'load_not_taken', until: 20 })
  const running = { version: null, number: null, elf: 'ab', at: 2 }
  expect(troubleOf([waiting], running, 10)).toBe(waiting)
  expect(troubleOf([waiting], running, 20)).toBeUndefined()
})

test('reasons in the file are told apart from those of the board', () => {
  expect(isInTheFile({ code: 'load_chip', detail: '' })).toBe(true)
  expect(isInTheFile({ code: 'load_network_off', detail: '' })).toBe(false)
})

test('chips and revisions read as they are printed', () => {
  expect(chipName('esp32')).toBe('ESP32')
  expect(chipName('esp32s3')).toBe('ESP32-S3')
  expect(chipName('esp8266')).toBe('ESP8266')
  const program = { lowest: 0, highest: 399 } as LoadProgram
  expect(revisionsOf(program)).toBe('v0.0–v3.99')
  expect(revisionsOf({ ...program, highest: null })).toBe('')
  expect(revisionsOf({ ...program, lowest: 301, highest: null })).toBe('≥ v3.1')
})
