import { useBridges } from './queries'
import type { Bridge, Device, DriverInfo, Purpose } from './types'

/** The driver that stands for a program of the maker on an engineering computer. */
export const MAKER_PROGRAM = 'engineering-pc'

/** The programs of a computer for one purpose, by name. */
export const offered = (bridge: Bridge | undefined, purpose: Purpose) =>
  bridge?.tools.filter((t) => t.purpose === purpose).map((t) => t.name) ?? []

/** The protocols that show the state of a device. The maker's program only fetches and loads what is in it. */
export const protocols = (drivers: DriverInfo[]) => drivers.filter((d) => d.id !== MAKER_PROGRAM)

/** The programs chosen for a device and the computer they are on, or nothing where another way leads to its program. */
export function useTools(device: Device): string | undefined {
  const bridges = useBridges().data
  if (device.program?.driver !== MAKER_PROGRAM) return undefined
  const { bridge, read, write } = device.program.options as Record<string, string | undefined>
  const names = [...new Set([read, write].filter(Boolean))].join(', ')
  return [names, bridges?.find((b) => b.id === bridge)?.name].filter(Boolean).join(' · ')
}

/** How a bridge is named in a choice. */
export const computerOf = (b: Bridge) => (b.host && b.host !== b.name ? `${b.name} (${b.host})` : b.name)
