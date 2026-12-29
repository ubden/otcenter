import type { Claim, Device, DeviceInput, DeviceStatus, DriverInfo, Family, OptionSpec, Text } from '../../api/types'

export type Options = Record<string, string>

type Settings = Pick<DeviceInput, 'driver' | 'options' | 'port'>

/** Connection settings as the library writes them, with the port among the options. */
export function settingsOf({ driver, driver_options }: Pick<Family, 'driver' | 'driver_options'>): Settings {
  const { port, ...options } = driver_options
  return { driver, options, port: port ? Number(port) : null }
}

/**
 * Other ways to reach a device than the chosen one. `when` is missing for the usual way, which
 * is only news for somebody whose choice the library does not know.
 */
export function otherWays(
  family: Pick<Family, 'driver' | 'driver_options' | 'other_drivers'>,
  chosen: string | null,
): { settings: Settings; when?: Text }[] {
  const others = family.other_drivers.map((o) => ({ settings: settingsOf(o), when: o.when }))
  const known = [family, ...family.other_drivers].some((o) => o.driver === chosen)
  const ways = known ? others : [{ settings: settingsOf(family) }, ...others]
  return ways.filter(({ settings: { driver } }) => driver && driver !== chosen)
}

/** What an option stands at while nothing was entered. */
export const standing = (o: OptionSpec, options: Options) => options[o.key] ?? o.default

/** An option that depends on another one has no meaning before that one is set. */
export const applies = (o: OptionSpec, all: OptionSpec[], options: Options) => {
  const [key, value] = o.only_with ?? []
  const other = all.find((x) => x.key === key)
  return !other || standing(other, options) === value
}

/** Sets one option and forgets the ones that lose their meaning with it. */
export const withOption = (all: OptionSpec[], options: Options, key: string, value: string): Options => {
  const next = { ...options, [key]: value }
  return Object.fromEntries(
    Object.entries(next).filter(([k]) => all.every((o) => o.key !== k || applies(o, all, next))),
  )
}

/** The settings that reach the device a claim speaks of, or null while OTCenter cannot read it. */
export function settingsFor(c: Claim, options: Options): Partial<DeviceInput> | null {
  if (c.driver) {
    const way = Object.entries(options).filter(([key]) => key.startsWith('tls'))
    return { driver: c.driver, options: { ...Object.fromEntries(way), ...c.options } }
  }
  // These answer at their own address, with an account of their own.
  if (c.kind.startsWith('shelly') && c.address) {
    return { driver: 'shelly', host: c.address, port: null, options: {}, username: '' }
  }
  return null
}

/**
 * A board that is reached at the same broker with the same account. Its stored password
 * serves the next board too, so that nobody types it for each one.
 */
export function lenderOf(
  f: Pick<DeviceInput, 'driver' | 'host' | 'port' | 'username' | 'options'>,
  devices: Device[],
  drivers: DriverInfo[],
): Device | undefined {
  const boards = new Set(drivers.filter((d) => d.transport === 'mqtt').map((d) => d.id))
  const host = f.host.trim().toLowerCase()
  const sealed = (o: DeviceInput['options']) => (o as Options).tls === 'on'
  if (!host || !boards.has(f.driver ?? '')) return
  return devices.find(
    (d) =>
      d.has_password &&
      boards.has(d.driver ?? '') &&
      d.host.toLowerCase() === host &&
      (d.port ?? null) === (f.port ?? null) &&
      d.username === f.username &&
      // What was only ever sent encrypted does not go over the wire in the open.
      (sealed(f.options) || !sealed(d.options)),
  )
}

/** The key a computer presented and nobody has confirmed yet. */
export function unconfirmedKey(status: DeviceStatus | null | undefined) {
  const found = status?.diagnostics.find((d) => d.code.startsWith('ssh.host_key_'))
  // A changed key is named after the one that was expected.
  const seen = found?.text.en.match(/SHA256:[\w+/]{43}/g)?.at(-1)
  return found && seen ? { seen, changed: found.code === 'ssh.host_key_changed' } : null
}
