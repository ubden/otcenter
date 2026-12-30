import { expect, test } from 'vitest'
import { lines, secondOf } from './copied'
import type { CopyTarget } from './types'

test('a stream is cut into its lines wherever its pieces end', () => {
  const got: string[] = []
  const take = lines((line) => got.push(line))
  for (const part of ['{"a"', ':1}\n{"b":2}\n\n{"c', '":3}', '\n{"d"']) take(part)
  expect(got).toEqual(['{"a":1}', '{"b":2}', '{"c":3}'])
})

test('a version names the places where it lies and those it still has to go to', () => {
  const target = (id: string, more: Partial<CopyTarget> = {}) =>
    ({ id, name: id.toUpperCase(), enabled: true, images: false, ...more }) as CopyTarget
  const targets = [target('nas', { images: true }), target('usb'), target('old', { enabled: false })]
  const at = secondOf(
    [
      { id: 'v1', targets: ['nas', 'old'] },
      { id: 'i1', targets: ['nas'] },
    ],
    targets,
  )
  expect(at('v1')).toEqual({ there: ['NAS', 'OLD'], waiting: ['USB'] })
  // A place that takes no images is not waited for.
  expect(at('i1', true)).toEqual({ there: ['NAS'], waiting: [] })
  expect(at('v2')).toEqual({ there: [], waiting: ['NAS', 'USB'] })
  expect(secondOf([], [target('usb')])('i1', true)).toBeNull()
})
