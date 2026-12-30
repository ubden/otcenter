import { expect, test } from 'vitest'
import { indexed } from './indexed'

test('everybody who asks for the same list gets the same index', () => {
  const byId = indexed((x: { id: string }) => x.id)
  const list = [{ id: 'a' }, { id: 'b' }]
  const index = byId(list)
  expect(index.get('b')).toBe(list[1])
  expect(byId(list)).toBe(index)
  expect(byId([list[0]!]).has('b')).toBe(false)
})

test('without a list the index is empty, also after there was one', () => {
  const byId = indexed((x: { id: string }) => x.id)
  expect(byId(undefined).size).toBe(0)
  byId([{ id: 'a' }])
  expect(byId(undefined).size).toBe(0)
})
