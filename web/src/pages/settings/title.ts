import { useEffect } from 'react'

const PROGRAM = 'OTCenter'

/** The number in front stays: it says how many devices are in trouble, and the desktop program reads it. */
export const titled = (old: string, ...parts: string[]) =>
  (/^\(\d+\) /.exec(old)?.[0] ?? '') + [...parts, PROGRAM].join(' · ')

/** Names the window after a page inside another one: its own name, then that of the page around, which the frame knows. */
export function useTitle(...parts: string[]) {
  const names = parts.join('\n')
  useEffect(() => {
    const name = (list: string[]) => {
      const title = titled(document.title, ...list)
      if (document.title !== title) document.title = title
    }
    const set = () => name(names.split('\n'))
    set()
    // The frame writes its own title, whenever another device is in trouble too.
    const watcher = new MutationObserver(set)
    watcher.observe(document.head, { subtree: true, childList: true, characterData: true })
    return () => {
      watcher.disconnect()
      // On the way to the page around, the frame has nothing new to write.
      name(names.split('\n').slice(1))
    }
  }, [names])
}
