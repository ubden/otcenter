import { useI18n } from '../../i18n'
import { startOfDay } from '../log/days'
import { useMoments } from '../log/time'
import type { Ending, Group, Incident } from './incidents'

const sameDay = (a: number, b: number) => startOfDay(a) === startOfDay(b)

/** Says when something happened and how long it took. `within` a day its date is known already. */
export function useSpans(within?: number) {
  const { t, duration } = useI18n()
  const { on, time } = useMoments()
  const at = (x: number, inside?: boolean) => (within && sameDay(x, within) ? time(x) : on(x, inside))

  /** "Bugün 08:30–08:57", with the second day only when it is another one. */
  const range = ({ from, to, blind }: Incident) => {
    // Within the same minute the end would look like a mistake; the length tells the rest.
    if (to === null || blind || (to - from < 60_000 && time(to) === time(from))) return at(from)
    return sameDay(from, to) ? `${at(from)}–${time(to)}` : `${at(from)} – ${at(to, true)}`
  }
  /** What the time alone does not tell; empty for a moment. */
  const length = ({ from, to }: Incident, end: Ending) =>
    end === 'lasts'
      ? t('ev_lasts', { t: duration(Date.now() - from) })
      : end === 'over'
        ? t('ev_over', { t: duration((to ?? from) - from) })
        : end === 'moment'
          ? ''
          : t(`ev_${end}`)
  /** The first, the last and the time of all repetitions together. */
  const repeated = (group: Group) => {
    const [first, last] = [group.at(-1)!.from, group[0].from]
    const total = group.reduce((sum, { from, to, blind }) => sum + (to === null || blind ? 0 : to - from), 0)
    const values = { first: at(first, true), last: sameDay(first, last) ? time(last) : at(last, true) }
    return total ? t('ev_repeated_for', { ...values, t: duration(total) }) : t('ev_repeated', values)
  }
  return { at, range, length, repeated }
}
