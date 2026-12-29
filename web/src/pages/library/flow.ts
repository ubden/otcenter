import { useState } from 'react'
import { flushSync } from 'react-dom'
import { still } from '../../ui/scroll'

/** Whether things change place at once: the person asked for calm, or the browser cannot do it. */
export const calm = () => still() || !document.startViewTransition

/**
 * Lets a drawing flow from where it stands to where `change` puts it. Both places give what is
 * `moving` the same name for the browser, one at a time.
 */
export function useFlow<T>() {
  const [moving, setMoving] = useState<T>()
  const flow = (what: T | undefined, change: () => void | Promise<void>) => {
    if (calm()) return void change()
    flushSync(() => setMoving(() => what))
    document.startViewTransition(change).finished.finally(() => setMoving(undefined))
  }
  return [moving, flow] as const
}
