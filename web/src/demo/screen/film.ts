import type { Lang } from '../../prefs'
import { BUTTONS, Panel } from './panel'
import type { Box, Picture } from './picture'
import { OF_NOVNC, opening, update } from './rfb'

type Touch = [at: number, button: Box, down: boolean]
const press = (at: number, button: Box): Touch[] => [
  [at, button, true],
  [at + 0.3, button, false],
]
/** What somebody did at the panel, in seconds from the beginning. It is played again and again. */
const HANDS: Touch[] = [
  ...press(4, BUTTONS.faster),
  ...press(5.5, BUTTONS.faster),
  ...press(13, BUTTONS.stop),
  [17, BUTTONS.jog, true],
  [20, BUTTONS.jog, false],
  ...press(23, BUTTONS.reset),
  ...press(25, BUTTONS.start),
  ...press(31, BUTTONS.slower),
]
const ROUND = 40

/** Milliseconds between two pictures of the recording. */
const PACE = 200

/**
 * A recorded session, drawn while it is played: a file of the real thing would hold the same pictures.
 * Yields what the panel sent and when, in milliseconds from the beginning.
 */
export function* film(length: number, lang: Lang): Generator<{ at: number; data: Uint8Array }> {
  const panel = new Panel()
  let shown: Picture | undefined
  for (const data of opening(panel.picture(lang))) yield { at: 0, data }
  for (let at = 0; at <= length; at += PACE) {
    const [from, to] = [((at - PACE) / 1000) % ROUND, (at / 1000) % ROUND]
    for (const [when, [x, y, w, h], down] of HANDS)
      if (when > from && when <= to) panel.touch(x + w / 2, y + h / 2, down)
    if (at) panel.advance(PACE / 1000)
    const now = panel.picture(lang)
    const data = update(shown, now, OF_NOVNC)
    shown = now
    if (data) yield { at, data }
  }
}
