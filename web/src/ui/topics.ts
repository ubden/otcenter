import type { Event } from '../api/types'

const TROUBLE: Record<string, string> = {
  'device.fault': 'fault',
  'device.recovered': 'fault',
  'device.warning': 'warning',
  'device.cleared': 'warning',
}

/** What an event tells about. One that ends with a stroke stands for everything below it. */
export function topics({ kind, device_id: device, data }: Event): string[] {
  const d = (data ?? {}) as { findings?: { code: string }[]; left?: number; way?: string; target?: string }
  const trouble = TROUBLE[kind]
  if (trouble) {
    const all = `${device}|${trouble}|`
    const codes = (d.findings ?? []).map((f) => all + f.code)
    // Nothing of the kind is left, so older news about it say nothing any more.
    return codes.length && d.left !== 0 ? codes : [all]
  }
  if (kind === 'device.offline' || kind === 'device.online') return [`${device}|link`]
  if (kind.startsWith('way.')) return [`way|${d.way}`]
  if (kind === 'copy.lost' || kind === 'copy.back') return [`copy|${d.target}`]
  return []
}

/** Whether what is new tells about everything that the older one was about. */
export const covers = (fresh: string[] | undefined, old: string[] | undefined) =>
  !!old?.length && old.every((o) => fresh?.some((f) => f === o || (f.endsWith('|') && o.startsWith(f))))
