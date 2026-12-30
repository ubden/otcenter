import type {
  Account,
  BackupPolicy,
  Bridge,
  CopyTarget,
  DemoDevice,
  NetworkState,
  ScreenPolicy,
  Update,
} from '../../api/types'
import type { Key } from '../../i18n'
import type { Shown } from '../../ui/attention'
import { timeOfDay } from '../../ui/clock'
import { isPrivate } from './addresses'
import { endOf } from './release'

/** How a page of the settings stands now, in one line of the start page. */
export interface Now {
  key: Key
  values?: Record<string, string | number>
  mark?: Shown
  /** Something newer is there. That is no trouble and looks like none. */
  news?: boolean
}

/** The addresses of this server that can be reached from the internet. */
export const exposedOf = (address: string | null, all: string[]) =>
  (address ? [address] : all).filter((a) => !isPrivate(a))

export const backupsNow = (p: BackupPolicy): Now =>
  p.enabled
    ? { key: 'now_backups', values: { at: timeOfDay(p.daily_at), n: p.check_minutes } }
    : { key: 'now_backups_off' }

export const screensNow = (p: ScreenPolicy): Now =>
  p.record ? { key: 'now_screens', values: { n: p.keep_days } } : { key: 'now_screens_off' }

export function networkNow({ access, running, error, urls, addresses }: NetworkState): Now {
  if (error) return { key: 'now_network_failed', mark: 'fault' }
  const open = access.enabled ? exposedOf(access.address, addresses) : []
  if (open.length) return { key: 'now_network_public', values: { ip: open.join(', ') }, mark: 'warning' }
  if (!running) return { key: access.enabled ? 'now_network_starts' : 'now_network_off' }
  return urls[0] && urls.length === 1
    ? { key: 'now_network_at', values: { url: urls[0] } }
    : { key: 'now_network_on', values: { n: urls.length } }
}

const SILENT = 5 * 60_000

/** Whether a bridge that was there before has gone quiet; `at` is when the server was asked. */
export const isSilent = (b: Bridge, at: number) => b.last_seen !== null && b.last_seen < at - SILENT

export function bridgesNow(list: Bridge[], at: number): Now {
  const silent = list.filter((b) => isSilent(b, at))
  if (silent.length === 1) return { key: 'bridge_silent', values: { name: silent[0]!.name }, mark: 'warning' }
  if (silent.length) return { key: 'now_bridges_silent', values: { n: silent.length }, mark: 'warning' }
  return list.length ? { key: 'now_bridges', values: { n: list.length } } : { key: 'now_bridges_none' }
}

export function usersNow(list: Account[]): Now {
  const off = list.filter((u) => u.disabled).length
  return off
    ? { key: 'now_users_off', values: { n: list.length, off } }
    : { key: 'now_users', values: { n: list.length } }
}

/** Nobody can tell whether the code was kept. That its file is broken shows when a copy misses it. */
export const recoveryNow = (targets: CopyTarget[]): Now =>
  targets.some((t) => t.enabled && t.error_code === 'copy_no_key')
    ? { key: 'now_recovery_bad', mark: 'warning' }
    : { key: 'now_recovery' }

/** Without `update` only the version is known, or may be known. */
export function aboutNow(version: string, update?: Update): Now {
  if (!update?.found) return { key: 'now_version', values: { version } }
  const values = { version, to: update.found.version }
  return endOf(update, version) === 'failed'
    ? { key: 'now_update_failed', values, mark: 'warning' }
    : { key: 'now_update', values, news: true }
}

export const demoNow = (list: DemoDevice[]): Now =>
  list.length ? { key: 'now_demo', values: { n: list.length } } : { key: 'now_demo_none' }
