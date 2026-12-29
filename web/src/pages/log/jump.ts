import { still } from '../../ui/scroll'

/** Brings a line of a record into view, marks it for a moment and hands it the keyboard. */
export function jumpTo(el: HTMLElement | null | undefined) {
  if (!el) return
  const day = el.dataset.day !== undefined
  el.scrollIntoView({ block: day ? 'start' : 'center', behavior: still() ? 'instant' : 'smooth' })
  if (day) return
  el.removeAttribute('data-found')
  // Starts the mark again when the same line is asked for twice.
  requestAnimationFrame(() => el.setAttribute('data-found', ''))
  setTimeout(() => el.removeAttribute('data-found'), 2000)
  const target = el.querySelector<HTMLElement>('[data-seen], a, summary')
  target?.focus({ preventScroll: true })
}
