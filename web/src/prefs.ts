import { create } from 'zustand'
import { persist } from 'zustand/middleware'

export type Theme = 'system' | 'light' | 'dark'
export type Lang = 'tr' | 'en'

interface Prefs {
  theme: Theme
  lang: Lang
  /** Size of the drawings in the area view, in pixels per millimetre. */
  scale: number
  set: (change: Partial<Omit<Prefs, 'set'>>) => void
}

export const usePrefs = create<Prefs>()(
  persist(
    (set) => ({
      theme: 'system',
      lang: navigator.language.startsWith('tr') ? 'tr' : 'en',
      scale: 0.75,
      set,
    }),
    { name: 'otcenter' },
  ),
)

const dark = matchMedia('(prefers-color-scheme: dark)')

function apply() {
  const { theme, lang } = usePrefs.getState()
  const isDark = theme === 'dark' || (theme === 'system' && dark.matches)
  document.documentElement.dataset.theme = isDark ? 'dark' : 'light'
  document.documentElement.lang = lang
}

usePrefs.subscribe(apply)
dark.addEventListener('change', apply)
apply()
