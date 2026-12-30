import { expect, test } from 'vitest'
import type { FileChange, Version, VersionDetail } from '../../../api/types'
import { approvedOf, cut, listedWith, momentsOf, PART, periodsOf, placesOf, shortName, touchedBy } from './life'

const version = (number: number, more: Partial<Version> = {}): Version => ({
  id: `v${number}`,
  device_id: 'd',
  number,
  stream: 'device',
  reason: 'change',
  at: new Date(2026, 5, number).getTime(),
  actor: '',
  note: '',
  commit_id: '',
  content_hash: `hash${number}`,
  identity: null,
  missing: [],
  restorable: true,
  protected: false,
  changes: { files: [], total: 0 },
  files: 1,
  size: 1,
  approved_by: null,
  approved_at: null,
  ...more,
})
const change = (path: string, logic: boolean | null, kind: FileChange['kind'] = 'changed'): FileChange => ({
  path,
  kind,
  logic,
})
const changed = (...files: FileChange[]) => ({ changes: { files, total: files.length } })

test('every line of versions has its own neighbours', () => {
  const [d3, p2, d1] = momentsOf([
    version(3, { ...changed(change('a', true)), content_hash: 'hash1' }),
    version(2, { stream: 'project', ...changed(change('a', false)) }),
    version(1),
  ])
  expect([d3!.nature, p2!.nature, d1!.nature]).toEqual(['logic', 'same', 'first'])
  expect(d3!.previous?.number).toBe(1)
  expect(p2!.previous).toBeUndefined()
  expect(d1!.until).toBe(d3!.v.at)
  expect(d3!.same?.number).toBe(1)
})

test('an unchanged program is only claimed when everything was compared', () => {
  const natures = momentsOf([
    version(3, changed(change('a', false), change('b', null))),
    version(2, { changes: { files: [change('a', false)], total: 201 } }),
    version(1, changed(change('a', null, 'added'))),
  ]).map((m) => m.nature)
  expect(natures).toEqual(['open', 'open', 'open'])
})

test('the version approved last counts, not the newest one', () => {
  const list = [version(3, { approved_at: 10 }), version(2), version(1, { approved_at: 20 })]
  expect(approvedOf(list, 'device')?.number).toBe(1)
  expect(approvedOf(list, 'project')).toBeUndefined()
})

test('a long history is divided into months', () => {
  const at = (month: number, day: number) => ({ at: new Date(2026, month, day).getTime() })
  const long = periodsOf(momentsOf([version(3, at(8, 20)), version(2, at(8, 1)), version(1, at(2, 5))]))
  expect(long.map((p) => [p.unit, p.list.length])).toEqual([
    ['month', 2],
    ['month', 1],
  ])
  const short = periodsOf(momentsOf([version(2, at(8, 20)), version(1, at(8, 1))]))
  expect(short.map((p) => p.unit)).toEqual(['day', 'day'])
})

test('texts inside a file are places of their own', () => {
  const file = (path: string) => ({
    path,
    class: 'source_export' as const,
    format: 'l5x',
    size: 1,
    sha256: '',
    text_hash: null,
    protected: false,
  })
  const newest: VersionDetail = {
    version: version(2),
    files: [file('Line.L5X'), file('blocks/FC1.mc7')],
    texts: [
      { file: 'Line.L5X', path: 'tags.data', lang: 'data' },
      { file: 'Line.L5X', path: 'programs/Main.ladder', lang: 'ladder' },
      { file: 'blocks/FC1.mc7', path: 'block.txt', lang: 'plain' },
    ],
  }
  const places = placesOf(newest, [version(1, changed(change('old.txt', null, 'removed')))])
  expect(places.keys.map(shortName)).toEqual(['FC1', 'Main', 'tags', 'old.txt'])
  const texts = [{ path: 'tags.data', kind: 'changed' as const }]
  expect(touchedBy([{ ...change('Line.L5X', true), texts }], places).map((x) => shortName(x.key))).toEqual(['tags'])
  expect(touchedBy([change('Line.L5X', null, 'added')], places)).toHaveLength(2)
})

test('the way to an old version does not list everything that came after it', () => {
  const start = { from: 0, to: PART }
  expect(listedWith(5, start)).toEqual(start)
  expect(listedWith(5, start)).not.toBe(start)
  const far = listedWith(1990, start)
  expect(far.to - far.from).toBe(PART)
  expect(1990 >= far.from && 1990 < far.to).toBe(true)
  // The newest ones begin at the very first.
  expect(listedWith(3, far)).toEqual(start)
})

test('a part of the list keeps the periods it touches', () => {
  const months = periodsOf(momentsOf(Array.from({ length: 300 }, (_, i) => version(300 - i))))
  const some = cut(months, { from: 100, to: 140 })
  expect(some.flatMap((p) => p.list.map((m) => m.v.number))).toEqual(Array.from({ length: 40 }, (_, i) => 200 - i))
  expect(some.every((p) => months.some((m) => m.key === p.key))).toBe(true)
  expect(cut(months, { from: 0, to: 999 }).flatMap((p) => p.list)).toHaveLength(300)
})
