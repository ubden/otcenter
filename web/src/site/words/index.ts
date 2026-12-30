import { useEffect } from 'react'
import { usePrefs } from '../../prefs'
import { en } from './en'
import { tr, type Words } from './tr'

const ALL: Record<'tr' | 'en', Words> = { tr, en }

/** The words of the page in the language of the visitor. The program has its own dictionary. */
export const useWords = () => ALL[usePrefs((s) => s.lang)]
export const useLang = () => usePrefs((s) => s.lang)
export type { Words }

/** The name of the page in its tab, in the language of the words. */
export function useTitle(title: string) {
  useEffect(() => {
    document.title = title
  }, [title])
}
