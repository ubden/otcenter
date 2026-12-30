import type { DeviceStatus, Diagnostic } from '../api/types'
import type { Identity } from '../api/types/Identity'
import type { Standing } from '../api/types/Standing'
import type { Told } from '../api/types/Told'
import type { Health } from './recorded'
import type { World } from './world'

/** What an attempt to talk to a device has brought. */
export interface Outcome {
  health: Health
  latency: number | null
  identity: Identity | null
  /** Not the device is gone but what lies before it, such as a broker. */
  isWayLost?: boolean
}

type News = [kind: string, severity: 'info' | 'warning' | 'fault', data: Record<string, unknown>]

const RANK = { info: 0, warning: 1, fault: 2 }
const words = ({ code, text }: Diagnostic | Standing) => ({ code, text })

/** Findings that are over, and new ones. A port of `follow` in `monitor.rs`. */
function follow(told: Told, found: Diagnostic[], now: number): News[] {
  const news: News[] = []
  const lists = [
    { of: 'faults', begins: 'device.fault', ends: 'device.recovered', severity: 'fault', least: 'fault' },
    { of: 'warnings', begins: 'device.warning', ends: 'device.cleared', severity: 'warning', least: 'info' },
  ] as const
  for (const { of, ends, least } of lists) {
    const lasts = (s: Standing) => found.some((d) => d.code === s.code && RANK[d.severity] >= RANK[least])
    const gone = told[of].filter((s) => !lasts(s))
    told[of] = told[of].filter(lasts)
    let left = told[of].length + gone.length
    // Each with the time of its own.
    for (const since of new Set(gone.map((s) => s.since))) {
      const over = gone.filter((s) => s.since === since)
      left -= over.length
      news.push([ends, 'info', { after_ms: now - since, findings: over.map(words), left }])
    }
  }
  for (const { of, begins, severity } of lists) {
    const fresh = found.filter((d) => d.severity === severity && !told[of].some((s) => s.code === d.code))
    if (!fresh.length) continue
    news.push([begins, severity, { findings: fresh.map(words) }])
    told[of] = [...told[of], ...fresh.map((d) => ({ ...words(d), since: now }))]
  }
  return news
}

/** The next state of a device, and what there is to tell. A port of `merge` in `monitor.rs`. */
export function merge(before: DeviceStatus | undefined, device_id: string, out: Outcome, now: number) {
  const { health } = out
  const isGone = health.condition === 'offline'
  const wasGone = before?.condition === 'offline'
  const told: Told = structuredClone(before?.told ?? { faults: [], warnings: [], mode: 'unknown' })
  const wasMode = told.mode
  const isHeard = !isGone && !out.isWayLost
  const troubles = isHeard ? follow(told, health.diagnostics, now) : []
  if (health.mode !== 'unknown') told.mode = health.mode
  const next: DeviceStatus = {
    ...health,
    device_id,
    latency_ms: out.latency,
    identity: out.identity ?? before?.identity ?? null,
    checked_at: now,
    last_seen: isHeard ? now : (before?.last_seen ?? null),
    since: before && before.condition === health.condition ? before.since : now,
    told,
  }
  const news: News[] = []
  if (isGone && !wasGone) news.push(['device.offline', 'fault', { error: health.error_kind }])
  if (before && wasGone && isHeard) news.push(['device.online', 'info', { after_ms: now - before.since }])
  news.push(...troubles)
  if (before && wasMode !== health.mode && wasMode !== 'unknown' && health.mode !== 'unknown') {
    const isRest = ['stop', 'program', 'pause'].includes(health.mode)
    news.push(['device.mode', isRest ? 'warning' : 'info', { from: wasMode, to: health.mode }])
  }
  return { next, news }
}

/** Keeps what a look at a device has brought, and tells it to every window. */
export function noted(world: World, id: string, out: Outcome): DeviceStatus {
  const { next, news } = merge(world.status.get(id), id, out, Date.now())
  world.status.set(id, next)
  world.publish({ type: 'status', data: next })
  for (const [kind, severity, data] of news) world.event(id, kind, severity, data as never)
  return next
}
