import { type ReactNode, StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import '../prefs'
import '../styles.css'
import './site.css'

/** Puts one of the pages on the screen. Each brings its own file, so that the browser can fetch all of it at once. */
export const show = (page: ReactNode) =>
  createRoot(document.getElementById('root')!).render(<StrictMode>{page}</StrictMode>)
