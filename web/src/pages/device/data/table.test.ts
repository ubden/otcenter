import { expect, test } from 'vitest'
import type { LineRow } from '../../../api/types'
import { cellsOf, formOf, hasFormula, inSight, sheetOf, shortened, told } from './table'

/** Rows as the server sends them: `-` gone, `+` new, everything else in both. */
function diff(...lines: string[]): LineRow[] {
  let [o, n] = [0, 0]
  return lines.map((l) => {
    const kind = l[0] === '-' ? 'removed' : l[0] === '+' ? 'added' : 'same'
    return {
      kind,
      old: kind === 'added' ? null : ++o,
      new: kind === 'removed' ? null : ++n,
      text: l.slice(1),
      count: 0,
    }
  })
}

test('quoted cells keep their separators', () => {
  expect(cellsOf('1;"a;b";c', ';')).toEqual(['1', 'a;b', 'c'])
  expect(cellsOf('"5"" vana";2;', ';')).toEqual(['5" vana', '2', ''])
  expect(cellsOf('1;"a', ';')).toBeUndefined()
})

test('a table is known by its lines, and its names by the values below them', () => {
  expect(formOf(['No;Ürün;Şeker (kg)', '1;Limon;120,5'])).toEqual({ separator: ';', named: true })
  expect(formOf(['08:00:00;64,0;20', '08:00:10;64,2;22'])).toEqual({ separator: ';', named: false })
  expect(formOf(['time\tvalue', '1\t2'])).toEqual({ separator: '\t', named: true })
  expect(formOf(['1,2,3', '4,5,6'])).toEqual({ separator: ',', named: false })
  // Not two columns, but numbers with a decimal comma.
  expect(formOf(['12,5', '13,0'])).toBeUndefined()
  expect(formOf(['a text', 'of two lines'])).toBeUndefined()
  expect(formOf(['only;one'])).toBeUndefined()
})

const HEAD = ' No;Ürün;Şeker;Sıcaklık'

test('a changed value is told with its line and its column', () => {
  const sheet = sheetOf(diff(HEAD, '-1;Limon;120;65', '+1;Limon;120;67', ' 2;Vişne;150;70'))!
  expect(sheet.lines.map((l) => l.kind)).toEqual(['changed', 'same'])
  expect(sheet.lines[0]).toMatchObject({ old: 2, new: 2, cells: ['1', 'Limon', '120', '67'] })
  expect(told(sheet)).toEqual({
    cells: [{ line: 'Limon', column: 'Sıcaklık', place: 4, only: false, from: '65', to: '67' }],
    added: [],
    removed: [],
    columns: [],
  })
  expect(sheet.columns.map((c) => c.number)).toEqual([true, false, true, true])
})

test('lines find their partner although others came and went', () => {
  const sheet = sheetOf(
    diff(
      HEAD,
      '-1;Limon;120;65',
      '-2;Portakal;135;68',
      '-3;Vişne;150;70',
      '+2;Portakal;135;69',
      '+3;Vişne;155;70',
      '+4;Nar;90;60',
    ),
  )!
  expect(sheet.lines.map((l) => [l.kind, l.cells[1]])).toEqual([
    ['removed', 'Limon'],
    ['changed', 'Portakal'],
    ['changed', 'Vişne'],
    ['added', 'Nar'],
  ])
})

test('another number in front is still the same line', () => {
  const sheet = sheetOf(diff(HEAD, '-1;Limon;120;65', '+9;Limon;120;65'))!
  expect(told(sheet).cells).toMatchObject([{ column: 'No', from: '1', to: '9' }])
})

test('a list of names and values needs no name for its column', () => {
  const sheet = sheetOf(diff('-sıcaklık;180', '+sıcaklık;190', ' süre;40'))!
  expect(told(sheet).cells).toEqual([{ line: 'sıcaklık', column: '', place: 2, only: true, from: '180', to: '190' }])
})

test('a new column does not make every line a changed one', () => {
  const sheet = sheetOf(diff('-Ad;Süre', '-Su;5', '-Kostik;12', '+Ad;Isı;Süre', '+Su;20;5', '+Kostik;80;14'))!
  expect(sheet.columns.map((c) => [c.name, c.kind])).toEqual([
    ['Ad', 'same'],
    ['Isı', 'added'],
    ['Süre', 'same'],
  ])
  expect(sheet.lines.map((l) => l.kind)).toEqual(['same', 'changed'])
  expect(told(sheet).cells).toMatchObject([{ line: 'Kostik', column: 'Süre', from: '12', to: '14' }])
})

test('a column that went keeps its values, and a renamed one is the same', () => {
  const lost = sheetOf(diff('-Ad;Isı;Süre', '-Su;20;5', '+Ad;Süre', '+Su;5'))!
  expect(lost.columns.map((c) => [c.name, c.kind])).toEqual([
    ['Ad', 'same'],
    ['Süre', 'same'],
    ['Isı', 'removed'],
  ])
  expect(lost.lines[0]!.cells).toEqual(['Su', '5', '20'])
  const renamed = sheetOf(diff('-Ad;Süre', '+Ad;Süre (dk)', ' Su;5'))!
  expect(renamed.columns.map((c) => c.kind)).toEqual(['same', 'same'])
  expect(renamed.lines.map((l) => l.kind)).toEqual(['same'])
})

test('a text that is no table is left to the lines', () => {
  expect(sheetOf(diff(' Merhaba', '-dünya', '+hat'))).toBeUndefined()
  expect(sheetOf(diff('-a;1;"x', '+a;2;"x', ' y";3;4'))).toBeUndefined()
  expect(sheetOf([])).toBeUndefined()
})

test('a text with columns without end is no table', () => {
  const wide = (n: number) => ` ${Array.from({ length: n }, (_, i) => `c${i}`).join(';')}`
  const rows = (n: number) => diff(wide(n), wide(n).replace(/c/g, '1'))
  expect(sheetOf(rows(200))?.columns).toHaveLength(200)
  expect(sheetOf(rows(5000))).toBeUndefined()
})

test('cells that a spreadsheet would calculate are noticed', () => {
  for (const text of [
    '=1+1',
    'a;=cmd|x',
    '1,"=HYPERLINK(""http://x"")"',
    'a;@SUM(A1)',
    "x;+cmd|' /C calc'!A0",
    '\t-A1(2)',
  ])
    expect(hasFormula(diff(` ${text}`)), text).toBe(true)
  for (const text of ['Limon;-12,5;+3', '=====', 'a@b.com;x', '08:00;x=1', '-;-', 'Basınç;- yok'])
    expect(hasFormula(diff(` ${text}`)), text).toBe(false)
  expect(hasFormula(diff('-=1+1', '+2'))).toBe(false)
  const start = performance.now()
  hasFormula(diff(` ${' '.repeat(2_000_000)}`, ` ${';+a'.repeat(700_000)}`))
  expect(performance.now() - start).toBeLessThan(1000)
})

test('only the surroundings of a change stay', () => {
  const lines = sheetOf(diff(...Array.from({ length: 9 }, (_, i) => ` ${i};${i};x`), '-9;1;x', '+9;2;x'))!.lines
  expect(shortened(lines, 2).map((r) => (r.kind === 'gap' ? r.count : r.cells[0]))).toEqual([7, '7', '8', '9'])
  expect(shortened(lines.slice(0, 4))).toEqual([{ kind: 'gap', count: 4 }])
})

test('a long table draws only what is in sight', () => {
  expect(inSight(0, 320, 32, 20_000, 5)).toEqual([0, 15])
  expect(inSight(32_000, 320, 32, 20_000, 5)).toEqual([995, 1015])
  expect(inSight(640_000, 320, 32, 20_000, 5)).toEqual([19_995, 20_000])
})
