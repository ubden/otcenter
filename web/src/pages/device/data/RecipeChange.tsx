import { ArrowRight } from 'lucide-react'
import { useMemo, useRef } from 'react'
import { Link } from 'react-router'
import { useDataText } from '../../../api/data'
import type { Event } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { useNear } from '../../../ui/near'
import { Changes } from './Changes'
import { changeOf, partsOf, type Recipes } from './names'
import { sheetOf, told } from './table'

/** Files of one event that are told one by one. */
const NAMED = 3

/** What an event about recipes means: which value was another one, and the way to all of it. */
export function RecipeChange({ event }: { event: Event }) {
  const { t } = useI18n()
  const box = useRef<HTMLDivElement>(null)
  const near = useNear(box, 200, true)
  const link = 'inline-flex min-h-6 items-center gap-1 font-medium text-ink hover:underline'
  if (event.kind === 'data.failed' && event.device_id)
    return (
      <p className="text-[13px]">
        <Link to={`/cihaz/${event.device_id}?sekme=data`} viewTransition className={link}>
          {t('tab_data')}
          <ArrowRight size={13} />
        </Link>
      </p>
    )
  if (event.kind !== 'data.recipe_changed') return null
  const data = (event.data ?? {}) as Recipes
  const { changes = [], total = changes.length } = data
  const more = total - Math.min(NAMED, changes.length)
  // The sentence above has said what happened, and to which one if it is only one.
  const mixed = changeOf(data) === 'mixed'
  if (changes.length === 1 && more <= 0 && changes[0]!.content === null) return null
  return (
    <div ref={box} className="flex flex-col gap-1.5 text-[13px] text-ink-2">
      {changes.slice(0, NAMED).map((c) => {
        const { name } = partsOf(c.path)
        const compared = c.change === 'changed' && c.content !== null && !!c.older
        const what =
          mixed && c.change !== 'changed'
            ? t(c.change === 'added' ? 'data_recipe_added' : 'data_recipe_removed', { name })
            : changes.length > 1
              ? name
              : ''
        return (
          <div key={c.path} className={cx(!compared && 'flex flex-wrap items-center gap-x-3')}>
            {what && <p>{what}</p>}
            {compared && near && <Details content={c.content!} older={c.older!} />}
            {c.file && c.content !== null && (
              <Link to={`/cihaz/${event.device_id}/veri/${c.file}?yeni=${c.content}`} viewTransition className={link}>
                {t(compared ? 'data_see_change' : 'data_see_file')}
                <ArrowRight size={13} />
              </Link>
            )}
          </div>
        )
      })}
      {more > 0 && changes.length > 0 && (
        <Link to={`/cihaz/${event.device_id}?sekme=data`} viewTransition className={cx(link, 'self-start')}>
          {t('data_more_n', { n: more })}
          <ArrowRight size={13} />
        </Link>
      )}
    </div>
  )
}

function Details({ content, older }: { content: number; older: number }) {
  const { data } = useDataText(content, older)
  const found = useMemo(() => {
    const sheet = data?.type === 'lines' && !data.truncated ? sheetOf(data.rows) : undefined
    return sheet && told(sheet)
  }, [data])
  return found ? <Changes told={found} most={3} /> : null
}
