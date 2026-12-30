import { BadgeCheck, Lock } from 'lucide-react'
import { memo, useRef } from 'react'
import { Link } from 'react-router'
import type { Second } from '../../../api/copied'
import type { Stream, Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { useNear } from '../../../ui/near'
import { SecondSign } from '../../copies/SecondSign'
import { LoadHere } from '../load/LoadHere'
import { type Moment, type Places, shortName } from './life'
import { NatureMark } from './Node'
import { PartMap } from './PartMap'
import { useTouched } from './useTouched'
import { useAuthor } from './words'

/** Middle of the line of a stream, and what the lines take together. */
export const laneOf = (stream: Stream, both: boolean) => (both && stream === 'project' ? 44 : 16)
export const lanesWidth = (both: boolean) => (both ? 72 : 44)
const NAMES = 4
/** Middle of the point below the upper edge of its row. */
const NODE = 24

/** `newer` and `older` are the ends of a chosen pair, `other` cannot be compared with the choice. */
export type Choice = 'alone' | 'newer' | 'older' | 'between' | 'other' | undefined

interface EntryProps {
  m: Moment
  places: Places | undefined
  /** Both the device and the project have versions here. */
  both: boolean
  /** The heading above names only the month. */
  dated: boolean
  /** Lines that pass this version without stopping. */
  passing: boolean
  /** The newest of its line. */
  newest: boolean
  choice: Choice
  onChoose: (id: string) => void
  /** Begins to load a version into the device, where that is possible at all. */
  onLoad: ((v: Version) => void) | undefined
  /** Where it lies a second time. */
  second: Second | null | undefined
}

/** One version on the line: its point can be chosen for comparing, the rest opens it. */
export const Entry = memo(function Entry(props: EntryProps) {
  const { m, places, both, dated, passing, newest, choice, onChoose, onLoad, second } = props
  const { v, nature } = m
  const { t, locale, duration, text } = useI18n()
  const author = useAuthor()
  const box = useRef<HTMLLIElement>(null)
  const near = useNear(box, 400, true)
  const touched = useTouched(m, places, near)
  const verdict =
    nature === 'first'
      ? t('nature_first', { n: v.files })
      : t(nature === 'logic' ? 'logic_changed' : nature === 'same' ? 'logic_same' : 'nature_open')
  const time = new Date(v.at).toLocaleString(locale, {
    ...(dated && { day: 'numeric', month: 'short' }),
    hour: '2-digit',
    minute: '2-digit',
  })
  const names = nature === 'first' ? [] : touched.map((x) => shortName(x.key))
  const lane = laneOf(v.stream, both)
  const other: Stream = v.stream === 'device' ? 'project' : 'device'
  const line = 'absolute w-0.5 -translate-x-1/2'
  // Above the newest version the device leads on to now; a project has nothing newer.
  const upper = newest && v.stream === 'project' ? NODE : 0
  // Where a version can be loaded, the button takes the place of the map.
  const mapped = !onLoad && !!places && places.keys.length > 1 && nature !== 'first'
  const chosen = choice === 'alone' || choice === 'newer' || choice === 'older'

  return (
    <li ref={box} id={`v${v.number}`} className="jump-mark group/entry relative flex rounded-xl">
      <span className="relative shrink-0" style={{ width: lanesWidth(both) }}>
        {both && passing && (
          <span
            aria-hidden="true"
            className={cx(line, 'inset-y-0 bg-line-strong')}
            style={{ left: laneOf(other, both) }}
          />
        )}
        <span
          aria-hidden="true"
          className={cx(line, 'bg-line-strong')}
          style={{ left: lane, top: upper, ...(m.previous ? { bottom: 0 } : { height: NODE - upper }) }}
        />
        {(choice === 'newer' || choice === 'between' || choice === 'older') && (
          <span
            aria-hidden="true"
            className={cx(line, 'bg-accent')}
            style={{
              left: lane,
              top: choice === 'newer' ? NODE : 0,
              ...(choice === 'older' ? { height: NODE } : { bottom: 0 }),
            }}
          />
        )}
        <button
          type="button"
          aria-pressed={chosen}
          aria-label={t('choose_version', { n: v.number })}
          title={t('choose_version', { n: v.number })}
          disabled={choice === 'other'}
          onClick={() => onChoose(v.id)}
          className={cx(
            'absolute top-2 grid size-8 -translate-x-1/2 place-items-center rounded-full transition-[background-color,box-shadow] disabled:cursor-not-allowed',
            chosen
              ? 'bg-accent text-accent-ink ring-4 ring-accent-soft'
              : choice === 'between'
                ? 'text-accent'
                : cx(
                    'hover:bg-accent-soft hover:text-accent',
                    nature === 'same' || choice === 'other' ? 'text-ink-3' : 'text-ink',
                  ),
          )}
          style={{ left: lane }}
        >
          {chosen ? (
            <span className="text-xs font-semibold tabular-nums">{v.number}</span>
          ) : (
            <NatureMark nature={nature} />
          )}
        </button>
      </span>
      <div className="flex min-w-0 flex-1 flex-wrap items-start">
        <Link
          to={`/cihaz/${v.device_id}/surum/${v.id}`}
          viewTransition
          className={cx(
            'mb-1 grid min-w-0 flex-1 basis-72 gap-x-8 gap-y-2 rounded-xl px-3 py-2.5 transition-colors hover:bg-raised focus-visible:-outline-offset-2',
            !onLoad && 'md:grid-cols-[minmax(0,1fr)_232px]',
            choice === 'other' && 'opacity-55',
          )}
        >
          <span className="min-w-0">
            <span className="flex flex-wrap items-baseline gap-x-2.5">
              <span className="text-base font-semibold tabular-nums">v{v.number}</span>
              <span className="font-medium">{verdict}</span>
              {names.length > 0 && (
                <span className="min-w-0 break-words text-ink-2" title={v.changes.files.map((f) => f.path).join('\n')}>
                  {names.slice(0, NAMES).join(', ')}
                  {v.changes.total > v.changes.files.length || names.length > NAMES
                    ? ` ${t('and_more', { n: Math.max(names.length, v.changes.total) - Math.min(NAMES, names.length) })}`
                    : ''}
                </span>
              )}
            </span>
            {v.note && <span className="mt-0.5 block break-words">{v.note}</span>}
            <span className="mt-0.5 flex flex-wrap gap-x-3 text-[13px] text-ink-2">
              <time dateTime={new Date(v.at).toISOString()} className="tabular-nums">
                {time}
              </time>
              {both && <span>{t(`stream_${v.stream}`)}</span>}
              <span>{t(`why_${v.reason}`)}</span>
              <span className={v.actor ? '' : 'text-ink-3'}>{author(v)}</span>
              {m.until && v.stream === 'device' && (
                <span className="text-ink-3">{t('v_stayed', { t: duration(m.until - v.at) })}</span>
              )}
              <SecondSign at={second} />
            </span>
            {(v.approved_by || v.protected || m.same || (newest && v.missing.length > 0)) && (
              <span className="mt-1 flex flex-wrap gap-x-4 gap-y-0.5 text-[13px]">
                {v.approved_by && (
                  <span className="inline-flex items-center gap-1 font-medium text-ok">
                    <BadgeCheck size={14} />
                    {t('approved_by', { who: v.approved_by })}
                  </span>
                )}
                {m.same && <span className="text-ink-2">{t('v_returned', { n: m.same.number })}</span>}
                {v.protected && (
                  <span className="inline-flex items-center gap-1 text-ink-3">
                    <Lock size={13} />
                    {t('partly_protected')}
                  </span>
                )}
                {newest && v.missing.length > 0 && (
                  <span className="text-ink-3" title={v.missing.map((x) => text(x)).join('\n')}>
                    {t('v_lacks', { n: v.missing.length })}
                  </span>
                )}
              </span>
            )}
          </span>
          {mapped && (
            <span className="flex items-start pt-1">
              <PartMap places={places} touched={touched} />
            </span>
          )}
        </Link>
        {onLoad && <LoadHere v={v} near={near} onLoad={onLoad} />}
      </div>
    </li>
  )
})
