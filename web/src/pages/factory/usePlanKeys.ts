import { type RefObject, useEffect } from 'react'
import type { Direction } from './plan'
import { useStable } from './useStable'

const ARROWS: Record<string, Direction> = {
  ArrowLeft: 'left',
  ArrowRight: 'right',
  ArrowUp: 'up',
  ArrowDown: 'down',
}
/** Something in front of the plan that wants the keys for itself. */
const IN_FRONT = 'dialog[open], [aria-haspopup][aria-expanded=true]'

interface Actions {
  blocked: boolean
  undo?: () => void
  leave: () => void
  move?: (to: Direction) => void
  /** Arrow keys move without Shift. */
  moveFirst: boolean
  step: (to: Direction) => void
  zoom: (by: 'in' | 'out') => void
  fit: () => void
  /** Get the device that has the focus, if it is one on the plan. */
  open: (focused: string | undefined) => void
  choose: (focused: string) => void
  takeOff?: () => void
}

/** The keyboard on the plan. It also works when nothing has the focus. */
export function usePlanKeys(canvas: RefObject<HTMLElement | null>, actions: Actions) {
  const press = useStable((e: KeyboardEvent) => {
    const a = actions
    if (e.defaultPrevented || a.blocked || document.querySelector(IN_FRONT)) return
    const at = e.target as HTMLElement
    if (at.closest('input, textarea, select, [role=radiogroup]')) return
    if ((e.ctrlKey || e.metaKey) && !e.shiftKey && e.key.toLowerCase() === 'z') {
      e.preventDefault()
      return a.undo?.()
    }
    if (e.ctrlKey || e.metaKey || e.altKey) return
    if (e.key === 'Escape') return a.leave()
    // The menu of the program is not part of the plan. What lies around the plan has the focus when nothing else has.
    const around = at.contains(canvas.current)
    if (!around && !canvas.current?.contains(at) && !at.closest('[data-island]')) return
    const node = at.closest<HTMLElement>('.react-flow__node')
    const focused = node?.dataset.id
    const to = ARROWS[e.key]
    if (to) {
      e.preventDefault()
      if (e.shiftKey || a.moveFirst) return a.move?.(to)
      node?.blur()
      return a.step(to)
    }
    if (e.key === '+') return a.zoom('in')
    if (e.key === '-') return a.zoom('out')
    if (e.key === '0') return a.fit()
    if (at.closest('a, button')) return
    if (e.key === 'Enter') a.open(focused)
    else if (e.key === ' ' && focused) {
      e.preventDefault()
      a.choose(focused)
    } else if (e.key === 'Delete' || e.key === 'Backspace') a.takeOff?.()
  })
  useEffect(() => {
    addEventListener('keydown', press)
    return () => removeEventListener('keydown', press)
  }, [press])
}
