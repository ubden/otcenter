import { type ComponentType, useEffect, useState } from 'react'
import { useTitle, useWords } from '../words'
import { Hero } from './Hero'
import { keepPlace, wantsAll } from './place'

/** Without a network the first screen stays as it is, and the rest is asked for again. Milliseconds. */
const AGAIN = 5000

/** What follows the first screen, once it is wanted and there. */
function useStory(isWanted: boolean) {
  const [story, setStory] = useState<{ Story: ComponentType }>()
  useEffect(() => {
    if (!isWanted) return
    let timer = 0
    let hasLeft = false
    const load = () =>
      import('./Story').then(
        (m) => hasLeft || setStory({ Story: m.default }),
        () => {
          if (!hasLeft) timer = window.setTimeout(load, AGAIN)
        },
      )
    load()
    return () => {
      hasLeft = true
      clearTimeout(timer)
    }
  }, [isWanted])
  return story?.Story
}

/** The first screen stands on its own; what follows is fetched as soon as the browser has nothing to do. */
export function Landing() {
  const w = useWords().head
  useTitle(w.title)
  const [more, setMore] = useState(wantsAll)
  useEffect(keepPlace, [])
  useEffect(() => {
    if (more) return
    const go = () => setMore(true)
    const idle = window.requestIdleCallback?.(go, { timeout: 1500 }) ?? window.setTimeout(go, 400)
    addEventListener('scroll', go, { once: true, passive: true })
    addEventListener('hashchange', go)
    return () => {
      window.cancelIdleCallback?.(idle)
      removeEventListener('scroll', go)
      removeEventListener('hashchange', go)
    }
  }, [more])
  const Story = useStory(more)
  return (
    <div className="site bg-sheet">
      <a href="#anlat" className="site-skip">
        {w.skip}
      </a>
      <Hero />
      {Story ? <Story /> : <main id="anlat" className="min-h-dvh" />}
    </div>
  )
}
