/** What a window does that is still open while the server has got another version. */

/** Milliseconds in which somebody can read what happens before the window loads itself again. */
export const READ = 4000

/** `offers`: somebody works here, so only that person loads the window again. */
export type Stage = 'says' | 'offers' | 'reloads'

export interface Here {
  /** Something in the settings is not saved. */
  unsaved: boolean
  /** Somebody has typed into this page. */
  typed: boolean
  /** A dialog is open. It holds what was typed there, or work that is followed in it. */
  dialog: boolean
  pathname: string
  search: string
}

/** Somebody has taken control of a panel. After the restart that person wants it back, not a new page. */
export const controls = (pathname: string, search: string) =>
  /^\/cihaz\/[^/]+\/ekran\/?$/.test(pathname) && new URLSearchParams(search).get('kontrol') === '1'

export const isHeld = (h: Here) => h.unsaved || h.typed || h.dialog || controls(h.pathname, h.search)

/** Once it is only offered it stays an offer: nobody expects a page to go right after saving. */
export function nextStage(stage: Stage, held: boolean, ms: number): Stage {
  if (stage !== 'says') return stage
  if (held) return 'offers'
  return ms >= READ ? 'reloads' : 'says'
}

const OFTEN = 3
const LATELY = 10 * 60_000

/**
 * Whether the window may load itself again once more; `times` is when it did so before. An update
 * that falls back, or two servers behind one address, would else make it do nothing but that.
 */
export const mayReload = (times: number[], now: number) =>
  times.filter((at) => Math.abs(now - at) < LATELY).length < OFTEN

/** `born` is the version of the server that this window came from. */
export const isOutdated = (born: string | undefined, runs: string | undefined) => !!born && !!runs && born !== runs

/** Three numbers with dots between them. A server can also have gone back. */
export function isNewer(version: string, than: string) {
  const [a, b] = [version, than].map((v) => v.split('.').map(Number))
  const at = [0, 1, 2].find((i) => a![i] !== b![i])
  return at !== undefined && a![at]! > b![at]!
}
