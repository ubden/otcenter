import { expect, test } from 'vitest'
import type { RestoreFound } from '../../api/types'
import { againAt, chosenOf } from './found'

const found = (folder: string) => ({ folder, installation: `id of ${folder}` }) as RestoreFound

test('a new attempt asks for the code only while an installation is chosen', () => {
  const list = [found('hall'), found('hall (2)')]
  expect(chosenOf(list, 'hall (2)')).toBe(list[1])
  expect(againAt(chosenOf(list, 'hall'))).toBe('code')
  expect(againAt(chosenOf(list, undefined))).toBe('folder')
  // The page was loaded again while the server worked.
  expect(againAt(chosenOf([], 'hall'))).toBe('folder')
  expect(againAt(chosenOf([], undefined))).toBe('folder')
})

test('the folder of one installation itself is chosen as well', () => {
  const list = [found('')]
  expect(chosenOf(list, list[0]?.folder)).toBe(list[0])
  expect(againAt(chosenOf(list, ''))).toBe('code')
  expect(againAt(chosenOf(list, undefined))).toBe('folder')
})
