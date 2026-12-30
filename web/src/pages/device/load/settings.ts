import type { DeviceStatus } from '../../../api/types'

/** The name under which the program of the board looks for the file. */
export const SETTINGS_FILE = 'otcenter_config.h'

/** Holds the folder OTCenterNode, as the Arduino IDE wants it. */
export const LIBRARY_FILE = 'OTCenterNode.zip'

export const STEPS = [
  'load_trust_step_1',
  'load_trust_step_2',
  'load_trust_step_3',
  'load_trust_step_4',
  'load_trust_step_5',
] as const

/** The rule of the server: nothing, an address or a name that a board can look up. */
export const isTimeServer = (text: string) =>
  /^[a-z0-9.-]{0,253}$/i.test(text.trim()) && !text.trim().toLowerCase().endsWith('.local')

export function settingsPath(device: string, timeServer: string) {
  const server = timeServer.trim()
  const path = `/devices/${device}/load/settings`
  return server ? `${path}?${new URLSearchParams({ time_server: server })}` : path
}

/**
 * A board that has never answered still has to be prepared. While nothing is known about a
 * device it does not count as new, so that nothing opens only to close again.
 */
export const isNewBoard = (status: DeviceStatus | undefined) => !!status && status.last_seen === null
