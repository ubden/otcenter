import type { Entry } from '../../../api/queries'
import type { DeviceStatus, IoPoint, Metric } from '../../../api/types'
import type { Key } from '../../../i18n'

/** Yes or no signals that have words of their own: a door is open, water was found. */
const KNOWN = [
  'contact',
  'occupancy',
  'presence',
  'water_leak',
  'smoke',
  'gas',
  'carbon_monoxide',
  'vibration',
  'tamper',
  'state',
] as const
type Known = (typeof KNOWN)[number]

/** Somebody should go and look when these are on. */
const ALARMS: readonly Known[] = ['water_leak', 'smoke', 'gas', 'carbon_monoxide', 'tamper']

/** What a device tells about itself and not about its surroundings. */
const ITSELF = ['battery', 'linkquality', 'last_heard', 'device_temperature', 'uptime']

/** One value for the large display, in words that still have to be looked up. */
export interface Flag {
  id: string
  /** Name in the dictionary, or the word of the device. */
  name: Key | undefined
  label: string
  /** Which of several of the same kind, such as `l2`. */
  part: string
  word: Key | undefined
  /** Unknown when undefined. */
  on: boolean | undefined
  alarm: boolean
}

/** Devices that only report now and then: values matter there, not terminals. */
export const isReporter = (entry: Entry | undefined, driver: string | null) =>
  entry?.family.class === 'sensor' || driver === 'zigbee-device'

export function flagsOf(points: IoPoint[]): Flag[] {
  return points
    .filter((p) => !p.analog)
    .map((p) => {
      const kind = KNOWN.find((k) => p.address === k || p.address.startsWith(`${k}_`))
      const on = p.value == null ? undefined : p.value === 1
      return {
        id: p.address,
        name: kind && (`v_${kind}` as const),
        label: p.label || p.address,
        part: kind ? p.address.slice(kind.length + 1) : '',
        word:
          on === undefined ? undefined : kind ? (`v_${kind}_${on ? 'on' : 'off'}` as const) : on ? 'pin_on' : 'pin_off',
        on,
        alarm: !!kind && !!on && ALARMS.includes(kind),
      }
    })
}

export const flagName = (f: Flag, t: (key: Key) => string) => [f.name ? t(f.name) : f.label, f.part].join(' ').trim()

export interface Measured {
  /** Of the surroundings or the load. */
  values: Metric[]
  /** Battery, radio and the like. */
  own: Metric[]
  /** When the device last spoke, by the clock of the server. */
  heard: number | undefined
}

export function measured(status: DeviceStatus | undefined): Measured {
  const all = status?.metrics ?? []
  const battery = all.some((m) => m.id === 'battery')
  // The voltage of a battery says something about the sensor, that of a plug about the mains.
  const isOwn = (m: Metric) => ITSELF.includes(m.id) || (m.id === 'voltage' && battery)
  const heard = all.find((m) => m.id === 'last_heard')
  return {
    values: all.filter((m) => !isOwn(m)),
    own: all.filter((m) => isOwn(m) && m !== heard),
    heard: heard && status ? status.checked_at - heard.value * 1000 : undefined,
  }
}
