import type { Account, Bridge, DemoDevice, Device, DeviceClass, DeviceStatus, Role } from '../../api/types'
import { matches } from '../../text'
import type { Shown } from '../../ui/attention'
import { ROLES } from './roles'

/** From this many entries on a list gets a search field. */
export const MANY = 10

export interface Part<T> {
  rows: T[]
  /** The number of the page, from 1. */
  at: number
  pages: number
  /** The first and the last row, counted from 1. */
  from: number
  to: number
  total: number
}

/** One page of a list. When the list became shorter, a page behind its end is the last one. */
export function partOf<T>(list: T[], page: number, size: number): Part<T> {
  const pages = Math.max(1, Math.ceil(list.length / size))
  const at = Math.min(Math.max(1, Math.trunc(page) || 1), pages)
  const start = (at - 1) * size
  const rows = list.slice(start, start + size)
  return { rows, at, pages, from: rows.length && start + 1, to: start + rows.length, total: list.length }
}

/** A long text in pieces of so many lines, for the browser to lay out one by one. */
export function blocksOf(text: string, lines: number): string[] {
  const all = text.trimEnd().split(/\r?\n/)
  return Array.from({ length: Math.ceil(all.length / lines) }, (_, i) =>
    all.slice(i * lines, (i + 1) * lines).join('\n'),
  )
}

const count = <T, K>(list: T[], key: (x: T) => K) => {
  const out = new Map<K, number>()
  for (const x of list) out.set(key(x), (out.get(key(x)) ?? 0) + 1)
  return out
}

export interface DemoRow extends DemoDevice {
  /** Missing when somebody deleted the device from the plant. */
  device?: Device
  status?: DeviceStatus
  kind?: DeviceClass
  state?: Shown
}

/** The virtual devices by name; those without a device come last. */
export function demoRows(
  demo: DemoDevice[],
  devices: Device[],
  about: (d: Device) => Pick<DemoRow, 'status' | 'kind' | 'state'>,
  locale: string,
): DemoRow[] {
  const byHost = new Map<string, Device>()
  for (const d of devices) if (!byHost.has(d.host)) byHost.set(d.host, d)
  const order = new Intl.Collator(locale, { numeric: true })
  return demo
    .map((x) => {
      const device = byHost.get(x.host)
      return { ...x, device, ...(device && about(device)) }
    })
    .sort(
      (a, b) =>
        Number(!a.device) - Number(!b.device) ||
        order.compare(a.device?.name ?? a.host, b.device?.name ?? b.host) ||
        order.compare(a.host, b.host),
    )
}

/**
 * What passes the search and the filters, and what each choice would show beside the others.
 * The device that is `open` stays: a command there often takes it out of its own filter.
 */
export function siftDemo(
  rows: DemoRow[],
  { q, kind, state }: { q: string; kind: string; state: string },
  open?: string,
) {
  const hit = (r: DemoRow) => matches(q, r.device?.name, r.device?.asset_tag, r.host)
  const found = rows.filter(hit)
  const ofKind = (r: DemoRow) => !kind || r.kind === kind
  const ofState = (r: DemoRow) => !state || r.state === state
  return {
    rows: rows.filter((r) => r.host === open || (ofKind(r) && ofState(r) && hit(r))),
    states: count(found.filter(ofKind), (r) => r.state),
    kinds: count(found.filter(ofState), (r) => r.kind),
  }
}

/** The accounts that were asked for, those with the most rights first. */
export function siftUsers(users: Account[], { q, role }: { q: string; role: Role | '' }, locale: string) {
  const found = users.filter((u) => matches(q, u.name, u.username))
  const order = new Intl.Collator(locale, { numeric: true })
  return {
    rows: found
      .filter((u) => !role || u.role === role)
      .sort((a, b) => ROLES.indexOf(b.role) - ROLES.indexOf(a.role) || order.compare(a.name, b.name)),
    roles: count(found, (u) => u.role),
  }
}

export const siftBridges = (list: Bridge[], q: string) => list.filter((b) => matches(q, b.name, b.host))
