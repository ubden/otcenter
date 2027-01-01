import { expect, test, vi } from 'vitest'

test('every file with technical details passes its own check', async () => {
  const said: string[] = []
  const log = vi.spyOn(console, 'log').mockImplementation((line) => said.push(String(line)))
  const { process } = globalThis as unknown as { process: { exit: () => void } }
  const exit = vi.spyOn(process, 'exit').mockImplementation(() => undefined)
  // @ts-expect-error a script without types
  await import('../../../technical/check.mjs')
  log.mockRestore()
  exit.mockRestore()
  const found = said.join('\n')
  expect(found).toMatch(/^\d+ files, \d+ models/)
  expect(found).not.toMatch(/\d+ problems:/)
}, 120_000)
