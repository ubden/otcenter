import { expect, test } from 'vitest'
import type { Account, Bridge, CopyTarget, NetworkState, Update } from '../../api/types'
import { aboutNow, backupsNow, bridgesNow, networkNow, recoveryNow, usersNow } from './now'

const net = (x: Partial<NetworkState>): NetworkState => ({
  access: { enabled: true, port: 8471, address: null },
  running: true,
  error: null,
  fingerprint: 'ab',
  urls: ['https://192.168.1.10:8471'],
  addresses: ['192.168.1.10'],
  ...x,
})

test('network access says where it opens, and what is wrong with it', () => {
  expect(networkNow(net({}))).toEqual({ key: 'now_network_at', values: { url: 'https://192.168.1.10:8471' } })
  expect(networkNow(net({ access: { enabled: false, port: 8471, address: null }, running: false, urls: [] }))).toEqual({
    key: 'now_network_off',
  })
  expect(networkNow(net({ running: false, error: 'in use', urls: [] })).mark).toBe('fault')
  expect(networkNow(net({ addresses: ['192.168.1.10', '46.1.2.3'] }))).toMatchObject({
    values: { ip: '46.1.2.3' },
    mark: 'warning',
  })
})

test('a public address of a card that is not used is no trouble', () => {
  const access = { enabled: true, port: 8471, address: '192.168.1.10' }
  expect(networkNow(net({ access, addresses: ['192.168.1.10', '46.1.2.3'] })).mark).toBeUndefined()
})

const bridge = (name: string, last_seen: number | null) => ({ id: name, name, last_seen }) as Bridge
const NOW = 1_000_000_000

test('only a bridge that was there before can go quiet', () => {
  expect(bridgesNow([], NOW)).toEqual({ key: 'now_bridges_none' })
  expect(bridgesNow([bridge('A', NOW - 60_000), bridge('B', null)], NOW)).toEqual({
    key: 'now_bridges',
    values: { n: 2 },
  })
  expect(bridgesNow([bridge('A', NOW - 400_000), bridge('B', NOW)], NOW)).toMatchObject({
    key: 'bridge_silent',
    values: { name: 'A' },
    mark: 'warning',
  })
  expect(bridgesNow([bridge('A', 1), bridge('B', 2)], NOW)).toMatchObject({ values: { n: 2 }, mark: 'warning' })
})

test('a rule that a person has switched off is no trouble', () => {
  expect(backupsNow({ enabled: true, daily_at: 90, check_minutes: 15 }).values).toEqual({ at: '01:30', n: 15 })
  expect(backupsNow({ enabled: false, daily_at: 90, check_minutes: 15 }).mark).toBeUndefined()
})

test('a newer version is news and no trouble, unless it could not be installed', () => {
  const found = { version: '0.2.0' } as Update['found']
  const last = { from: '0.1.0', to: '0.2.0', at: 1, ok: false, code: 'update_not_installed' }
  expect(aboutNow('0.1.0')).toEqual({ key: 'now_version', values: { version: '0.1.0' } })
  expect(aboutNow('0.1.0', { found: null } as Update).key).toBe('now_version')
  const now = aboutNow('0.1.0', { found, last: null } as Update)
  expect(now).toEqual({ key: 'now_update', values: { version: '0.1.0', to: '0.2.0' }, news: true })
  expect(aboutNow('0.1.0', { found, last } as Update).mark).toBe('warning')
  expect(aboutNow('0.1.0', { found, last: { ...last, code: 'update_stopped' } } as Update).mark).toBeUndefined()
})

test('closed accounts are counted, and a broken recovery file is told', () => {
  expect(usersNow([{ disabled: false }, { disabled: true }] as Account[]).values).toEqual({ n: 2, off: 1 })
  expect(recoveryNow([{ enabled: true, error_code: 'copy_no_key' }] as CopyTarget[]).mark).toBe('warning')
  expect(recoveryNow([]).mark).toBeUndefined()
})
