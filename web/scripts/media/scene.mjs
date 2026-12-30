// The lit cabinet wall with real devices on it: cover of the README and picture for links.
import { SHOWCASE, stand } from './lib.mjs'

export const INK = '#EEF2F4'
export const INK2 = '#B4C0C7'
export const INK3 = '#8E9CA5'
export const ACCENT = '#93B4FF'
export const WARN = '#F6B24C'
export const GOOD = '#8FD3A8'
export const FAULT = '#FF7A70'

export const wall = (w, h) => `
<defs>
  <radialGradient id="l1" cx=".2" cy="-.25" r="1"><stop offset="0" stop-color="#5C7F8C" stop-opacity=".62"/><stop offset=".75" stop-color="#5C7F8C" stop-opacity="0"/></radialGradient>
  <radialGradient id="l2" cx=".9" cy="-.2" r=".95"><stop offset="0" stop-color="#4C63A8" stop-opacity=".5"/><stop offset=".75" stop-color="#4C63A8" stop-opacity="0"/></radialGradient>
  <linearGradient id="back" x2="0" y2="1"><stop offset="0" stop-color="#1D2A32"/><stop offset="1" stop-color="#121A20"/></linearGradient>
  <linearGradient id="rail" x2="0" y2="1"><stop offset="0" stop-color="#2A333A"/><stop offset=".13" stop-color="#57636B"/><stop offset=".42" stop-color="#8C98A0"/><stop offset=".55" stop-color="#57636B"/><stop offset=".88" stop-color="#4A555C"/><stop offset="1" stop-color="#232B31"/></linearGradient>
  <radialGradient id="halo"><stop offset="0" stop-color="${WARN}" stop-opacity=".55"/><stop offset="1" stop-color="${WARN}" stop-opacity="0"/></radialGradient>
</defs>
<rect width="${w}" height="${h}" fill="url(#back)"/><rect width="${w}" height="${h}" fill="url(#l1)"/><rect width="${w}" height="${h}" fill="url(#l2)"/>`

export const rail = (x, y, w, h) => `<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="2" fill="url(#rail)"/>`

/** Puts devices next to each other on one line. Numbers in the list are gaps in pixels. */
export function row(list, x, foot, scale) {
  const out = []
  for (const item of list) {
    if (typeof item === 'number') {
      x += item
      continue
    }
    const [id, options] = Array.isArray(item) ? item : [item]
    const placed = { id, ...stand(id, x, foot + (options?.down ?? 0), scale * (options?.scale ?? 1), options) }
    out.push(placed)
    x = placed.right
  }
  return out
}

export const TROUBLE = { ...SHOWCASE, run: false, error: true }
export const MARK = (x, y, s) =>
  `<svg x="${x}" y="${y}" width="${s}" height="${s}" viewBox="0 0 32 32"><rect width="32" height="32" rx="6" fill="#2456C7"/><g fill="none" stroke="#fff" stroke-width="2.4"><rect x="7" y="8" width="7" height="16" rx="1.2"/><rect x="18" y="8" width="7" height="9" rx="1.2"/><path d="M14 20.5h7.5V17"/></g><circle cx="10.5" cy="12" r="1.4" fill="#7CF0A6"/></svg>`
