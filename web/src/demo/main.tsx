import { createRoot } from 'react-dom/client'
import { createHashRouter } from 'react-router'
import { usePrefs } from '../prefs'
import { start } from '../start'
import { useToasts } from '../ui/Toasts'
import { install } from './install'
import { Sign } from './Sign'
import { wordsIn } from './words'

const lang = () => usePrefs.getState().lang
const isLibrary = () => location.hash.startsWith('#/kutuphane')

const server = install({ lang, needsLibrary: isLibrary })
usePrefs.subscribe((now, before) => {
  if (now.lang !== before.lang) void server().then((s) => s.again())
})
addEventListener('hashchange', () => {
  if (isLibrary()) void server().then((s) => s.fill())
})

/** A link to a file of the server would leave the demo and end nowhere. */
function hold(e: MouseEvent) {
  const link = e.target instanceof Element && e.target.closest('a[href^="/api/v1/"]')
  if (!link) return
  e.preventDefault()
  useToasts.getState().show({ text: wordsIn(lang()).noFile })
}
addEventListener('click', hold, true)
addEventListener('auxclick', hold, true)

document.body.classList.add('flex', 'flex-col')
document.getElementById('root')!.classList.add('min-h-0', 'flex-1')
const sign = document.createElement('div')
document.body.prepend(sign)
createRoot(sign).render(<Sign />)

start(createHashRouter)
