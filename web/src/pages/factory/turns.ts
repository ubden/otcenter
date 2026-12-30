import { useEffect, useState } from 'react'

/** So many drawings are made together with the page. A usual plan has no more kinds of devices. */
const AT_ONCE = 40
/** And so many in each frame after that: fewer take longer altogether, since every frame paints the plan. */
const EACH_FRAME = 24

let begun = 0
let asked = false
const waiting = new Set<() => void>()

function ask() {
  if (!asked) requestAnimationFrame(next)
  asked = true
}

function next() {
  asked = false
  begun = 0
  for (const show of [...waiting].slice(0, EACH_FRAME)) {
    waiting.delete(show)
    show()
  }
  if (waiting.size) ask()
}

/**
 * Whether a device may show its drawing now. The browser takes a few milliseconds to read a drawing
 * it has never seen, and a plan with hundreds of different devices would stand still for seconds.
 */
export function useTurn(free: () => boolean): boolean {
  const [may, setMay] = useState(() => free() || begun++ < AT_ONCE)
  useEffect(() => {
    ask()
    if (may) return
    const show = () => setMay(true)
    waiting.add(show)
    return () => {
      waiting.delete(show)
    }
  }, [may])
  return may
}
