import type { Condition, Device, DeviceStatus, RunMode, Text } from '../api/types'

/**
 * `none` is a device that OTCenter was told not to contact. `told` is one that nobody hears now
 * and that was in trouble when it was last heard.
 */
export type Shown = Condition | 'none' | 'told'

/** Modes in which a machine does not do its work. */
export const RESTS: RunMode[] = ['stop', 'program', 'pause']

const hasTold = ({ told }: DeviceStatus) =>
  told.faults.length > 0 || told.warnings.length > 0 || RESTS.includes(told.mode)

export const shown = (d: Device, s: DeviceStatus | undefined): Shown =>
  !d.driver || !d.host ? 'none' : !s ? 'unknown' : s.condition === 'unknown' && hasTold(s) ? 'told' : s.condition

/** Worst first, for sorting and for summing up an area. */
export const URGENCY: Shown[] = ['fault', 'offline', 'warning', 'told', 'unknown', 'reachable', 'ok', 'none']
export const worst = (list: Shown[]): Shown => URGENCY.find((c) => list.includes(c)) ?? 'none'

/** Whether a device needs somebody. Every page counts by this. */
export const alarming = (c: Shown) => c === 'fault' || c === 'offline' || c === 'warning' || c === 'told'

/**
 * Everything that needs somebody. A lost way counts once, however many devices stand behind it:
 * that their state is unknown is no trouble of their own.
 */
export const troubles = (devices: Device[], statuses: Map<string, DeviceStatus>, ways: string[] = []): Shown[] => [
  ...ways.map(() => 'offline' as const),
  ...devices.map((d) => shown(d, statuses.get(d.id))).filter(alarming),
]

const HEADLINES = ['fault', 'way', 'offline', 'warning', 'told', 'unknown'] as const

/** What is said first about the plant: the worst that there is, and how many times. */
export function headline(states: Shown[], ways: number) {
  const count = (c: (typeof HEADLINES)[number]) => (c === 'way' ? ways : states.filter((s) => s === c).length)
  const c = HEADLINES.find(count)
  return c && { c, n: count(c) }
}

/**
 * A broker, or `part (broker)` when only something at it is down. The server writes "TLS" behind
 * an encrypted address, unless the part says it already.
 */
function parts(way: string) {
  const [, part, inner] = /^(.*) \((.*:\d+(?:, TLS)?)\)$/.exec(way) ?? []
  const [, address, tls] = /^(.*?)( \(TLS\)|, TLS)?$/.exec(inner ?? way) ?? []
  return { part, address, sealed: !!tls || isTls(part) }
}

const isTls = (part: string | undefined) => /^TLS( [0-9a-f]{8})?$/.test(part ?? '')

/** The finding by which a device says that this way is the reason, as the MQTT drivers write it. */
function lostBy(d: Device, s: DeviceStatus, way: string) {
  const { part, address, sealed } = parts(way)
  const option = (key: string) => d.options[key]?.trim() ?? ''
  const isSealed = option('tls') === 'on'
  const port = d.port ?? (isSealed ? 8883 : 1883)
  if (isSealed !== sealed || `${d.host.trim()}:${port}`.toLowerCase() !== address) return
  const user = d.has_password ? d.username.trim() : ''
  return s.diagnostics.find(({ code }) => {
    if (code === 'zigbee.bridge_offline') return part === (option('base_topic') || 'zigbee2mqtt')
    if (code === 'mqtt.tls') return isTls(part)
    if (code === 'mqtt.broker' && !part) return true
    return (code === 'mqtt.login' || code === 'mqtt.broker') && part === (user ? `MQTT ${user}` : 'MQTT')
  })
}

export interface LostWay {
  way: string
  /** The devices of which nobody knows anything because of it. Without it nobody can tell. */
  devices?: number
  /** What is wrong with the way. */
  text?: Text
}

/** What the devices tell about each way that is lost. */
export function lostWays(ways: string[], devices: Device[], statuses: Map<string, DeviceStatus>): LostWay[] {
  return ways.map((way) => {
    const found = devices.flatMap((d) => {
      const s = statuses.get(d.id)
      const cut = s && ['unknown', 'told'].includes(shown(d, s)) ? lostBy(d, s, way) : undefined
      return cut ? [cut] : []
    })
    const { part, address } = parts(way)
    // Which certificate a device expects is not told here, so two such ways cannot be kept apart.
    const same = ways.filter((w) => parts(w).address === address && isTls(parts(w).part))
    if (!found[0] || (isTls(part) && same.length > 1)) return { way }
    return { way, devices: found.length, text: found[0].text }
  })
}
