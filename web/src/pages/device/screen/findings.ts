import type { ScreenCheck } from '../../../api/types'
import type { Shown } from '../../../ui/device'

/** The way to the picture, in the order in which OTCenter takes it. */
export const CHAIN = ['network', 'port', 'answer', 'security', 'login'] as const
export type LinkName = (typeof CHAIN)[number]

/** `weak` holds, but somebody should do something about it. `ahead` was not reached. */
export type LinkState = 'passed' | 'weak' | 'broken' | 'ahead'

/** Where each finding stopped. The two that opened the screen are not here. */
const BROKEN: Partial<Record<ScreenCheck['finding'], LinkName>> = {
  no_address: 'network',
  offline: 'network',
  off: 'port',
  blocked: 'port',
  other_port: 'port',
  silent: 'answer',
  not_vnc: 'answer',
  refused: 'answer',
  encrypted: 'security',
  password_needed: 'login',
  wrong_password: 'login',
}

export const LEVEL: Record<ScreenCheck['finding'], Shown> = {
  ready: 'ok',
  open: 'warning',
  no_address: 'unknown',
  offline: 'offline',
  off: 'warning',
  blocked: 'warning',
  other_port: 'warning',
  silent: 'warning',
  not_vnc: 'warning',
  password_needed: 'warning',
  wrong_password: 'warning',
  encrypted: 'warning',
  refused: 'warning',
}

/** The panel lets OTCenter look at its screen. */
export const isOpen = (check: ScreenCheck | null | undefined) => check?.finding === 'ready' || check?.finding === 'open'

/** How far OTCenter came. Without a check nothing is known. */
export function chainOf(check: ScreenCheck | null | undefined): { link: LinkName; state: LinkState }[] {
  if (!check) return CHAIN.map((link) => ({ link, state: 'ahead' }))
  const stop = BROKEN[check.finding]
  const at = stop ? CHAIN.indexOf(stop) : CHAIN.length
  return CHAIN.map((link, i) => ({
    link,
    state:
      i > at
        ? 'ahead'
        : i === at
          ? 'broken'
          : // Without a password there was nothing to sign in with.
            link === 'login' && check.finding === 'open'
            ? 'weak'
            : 'passed',
  }))
}

/** The size of the picture, which a successful check reports as "800 x 480 Name". */
export function pictureSize(check: ScreenCheck | null | undefined): string {
  const [, w, h] = (isOpen(check) && check?.detail.match(/^(\d+) x (\d+)/)) || []
  return w ? `${w} × ${h}` : ''
}
