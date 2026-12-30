import { onlineManager } from '@tanstack/react-query'
import { afterEach, expect, test, vi } from 'vitest'
import { queryClient } from './queries'

// The languages ask the browser for its colours.
vi.mock('../i18n', () => ({ useI18n: () => ({}) }))

afterEach(() => onlineManager.setOnline(true))

test('a server on this computer is asked although the network cable is out', async () => {
  onlineManager.setOnline(false)
  const read = queryClient.fetchQuery({ queryKey: ['devices'], queryFn: async () => 'read' })
  const written = queryClient
    .getMutationCache()
    .build(queryClient, { mutationFn: async () => 'written' })
    .execute(undefined)
  const late = new Promise((done) => setTimeout(() => done('nobody was asked'), 500))
  expect(await Promise.race([read, late])).toBe('read')
  expect(await Promise.race([written, late])).toBe('written')
})
