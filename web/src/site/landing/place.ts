/** Where the visitor was on the page, for the browsers that load it anew when somebody comes back. */
const KEY = 'otcenter-page'

const cameBack = () => {
  const [entry] = performance.getEntriesByType('navigation') as PerformanceNavigationTiming[]
  return entry?.type === 'reload' || entry?.type === 'back_forward'
}

export function keepPlace() {
  const keep = () => {
    try {
      sessionStorage.setItem(KEY, String(Math.round(scrollY)))
    } catch {
      // Without storage the page begins at its top.
    }
  }
  addEventListener('pagehide', keep)
  return () => removeEventListener('pagehide', keep)
}

function placeBefore(): number {
  try {
    return cameBack() ? Number(sessionStorage.getItem(KEY)) || 0 : 0
  } catch {
    return 0
  }
}

/** Whoever comes to a part of the page needs the whole of it. */
export const wantsAll = () => !!location.hash || placeBefore() > 0

/**
 * The browser looks for the place in the address, or for the one from before, while the page
 * is still short. This does it again once everything stands.
 */
export function findPlace() {
  const before = placeBefore()
  if (before) scrollTo({ top: before, behavior: 'instant' })
  else if (location.hash) document.getElementById(location.hash.slice(1))?.scrollIntoView({ behavior: 'instant' })
}
