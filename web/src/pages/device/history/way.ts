import type { BackupState, Device, DriverInfo } from '../../../api/types'

/**
 * How the program gets out of a device. `alone`: OTCenter reads it by itself. `stopped`: only
 * while somebody keeps the controller in STOP. `held`: once somebody allows it in the connection
 * settings. `never`: not over the network.
 */
export type Way = 'alone' | 'stopped' | 'held' | 'never'

export function wayOf(driver: DriverInfo | undefined, options: Record<string, string>): Way {
  const reads = (['program_read', 'image'] as const)
    .map((f) => driver?.capabilities.find((c) => c.function === f && c.access === 'automatic'))
    .find(Boolean)
  if (!reads) return 'never'
  if (driver?.options.some((o) => o.permits === 'program_read' && (options[o.key] ?? o.default) !== 'on')) return 'held'
  return reads.requires_stop ? 'stopped' : 'alone'
}

/** Where the program comes from: a connection of its own, or the one that shows the state. */
export const programOf = (d: Device) => d.program ?? { driver: d.driver, options: d.options }

/** Another program than the stored one is in the device: `sure`, or only a sign of it. */
export type Changed = 'sure' | 'maybe' | undefined

/** How well the program of a device is kept. */
export const backupOf = (b: BackupState | undefined) => ({
  /** The newest moment at which the stored program is known to be right. */
  at: Math.max(b?.verified_at ?? 0, b?.project_version_at ?? 0),
  failed: (b?.failures ?? 0) > 0,
  changed: (b?.changed_at == null ? undefined : b.change_is_sure ? 'sure' : 'maybe') as Changed,
})
