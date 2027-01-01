import type { ReactNode } from 'react'
import { Link } from 'react-router'
import { useDevices, useStatuses } from '../../api/queries'
import { useI18n } from '../../i18n'
import { type Shown, shown } from '../../ui/attention'

/** States in which the device itself or its port gave an answer just now. */
const ANSWERS: Shown[] = ['ok', 'warning', 'fault', 'reachable']

/** The devices of this model that stand in the plant already, and how many of them answer. */
export function InPlant({ model, none }: { model: string /** Also says that there is none. */; none?: boolean }) {
  const { t } = useI18n()
  const { data } = useDevices()
  const statuses = useStatuses()
  if (!data) return null
  const list = data.filter((d) => d.model_id === model)
  if (!list.length) return none ? <p className="mt-5 text-[13px] text-ink-2">{t('lib_not_in_plant')}</p> : null
  const answering = list.filter((d) => ANSWERS.includes(shown(d, statuses.get(d.id)))).length
  const links = list.slice(0, 3).map<ReactNode>((d, i) => (
    <span key={d.id}>
      {i > 0 && ', '}
      <Link to={`/cihaz/${d.id}`} viewTransition className="font-medium text-ink underline-offset-2 hover:underline">
        {d.name}
      </Link>
    </span>
  ))
  return (
    <p className="mt-5 text-[13px] text-ink-2">
      {t('lib_in_plant', { n: list.length, m: answering })} {links}
      {list.length > 3 && ` +${list.length - 3}`}
    </p>
  )
}
