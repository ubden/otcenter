import { useMemo } from 'react'
import { useI18n } from '../../i18n'
import { daysAgo } from './days'

/** Building these is slow and a long record needs them in every line, so they are kept. */
const kept = new Map<string, ReturnType<typeof formats>>()
function formats(locale: string) {
  const format = (options: Intl.DateTimeFormatOptions) => new Intl.DateTimeFormat(locale, options)
  return {
    clock: format({ hour: '2-digit', minute: '2-digit' }),
    day: format({ day: 'numeric', month: 'long' }),
    dated: format({ day: 'numeric', month: 'long', year: 'numeric' }),
    weekday: format({ weekday: 'long' }),
    short: format({ weekday: 'short', day: 'numeric' }),
  }
}

/** Moments the way people say them: "Bugün 08:30", "27 Aralık 08:30". */
export function useMoments() {
  const { t, locale } = useI18n()
  return useMemo(() => {
    if (!kept.has(locale)) kept.set(locale, formats(locale))
    const { clock, day, dated, weekday, short } = kept.get(locale)!
    const time = (at: number) => clock.format(at)
    const near = (at: number) => {
      const ago = daysAgo(at)
      return ago === 0 ? t('today') : ago === 1 ? t('yesterday') : undefined
    }
    const date = (at: number) => (new Date(at).getFullYear() === new Date().getFullYear() ? day : dated).format(at)
    return {
      time,
      date,
      /** Name of a day and what else identifies it. */
      dayName: (at: number): [string, string] => {
        const word = near(at)
        return word ? [word, `${date(at)}, ${weekday.format(at)}`] : [weekday.format(at), date(at)]
      },
      dayShort: (at: number) => near(at) ?? short.format(at),
      on: (at: number, inside = false) => {
        const word = near(at)
        return `${word ? (inside ? word.toLocaleLowerCase(locale) : word) : date(at)} ${time(at)}`
      },
    }
  }, [t, locale])
}
