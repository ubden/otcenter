import { ArrowRight, CheckCheck } from 'lucide-react'
import { type KeyboardEvent, type MouseEvent, memo, useCallback, useMemo, useRef, useState } from 'react'
import { Link, useViewTransitionState } from 'react-router'
import { useAreas, useCan, useDevices, useLibrary, useStatus } from '../../api/queries'
import type { Device } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, cx, ErrorNote, Heading, Modal } from '../../ui/base'
import { DeviceArt, Mark, STATE_COLOR, StateLabel, shown } from '../../ui/device'
import { RecipeChange } from '../device/data/RecipeChange'
import { type Ending, endingsIn, endingsOf, eventMark, type Group, grouped, type Incident, isSame } from './incidents'
import { waitingKey } from './loaded'
import { useEnding } from './useEnding'
import type { Seen } from './useSeen'
import { useSpans } from './words'

interface Case {
  key: string
  device: Device | undefined
  groups: Group[]
}

/** Nobody has seen it end, although nobody may be able to look now. */
const mayLast = (e: Ending) => e === 'lasts' || e === 'dark'

const idsOf = (groups: Group[]) => groups.flatMap((g) => g.map((x) => x.event.id))
/** Without those of lines that fold away: they are still there, but nobody can see where the keyboard is. */
const STAYS = '[data-seen]:not([data-leaving="true"] *)'
const buttonsIn = (box: HTMLElement | null) => [...(box?.querySelectorAll<HTMLElement>(STAYS) ?? [])]

interface Props extends Seen {
  list: Incident[]
  filtered: boolean
  missing: boolean
}

/** What nobody has looked at yet, one entry for each device. What may still last comes first. */
export function Waiting({ list, filtered, missing, leaving, error, seen }: Props) {
  const { t } = useI18n()
  const operator = useCan('operator')
  const devices = useDevices().data
  const ending = useEnding()
  const [asking, setAsking] = useState(false)
  const box = useRef<HTMLDivElement>(null)

  const cases = useMemo(() => {
    const by = new Map<string, Case>()
    for (const g of grouped(list)) {
      const key = g[0].event.device_id ?? ''
      const old = by.get(key)
      if (old) old.groups.push(g)
      else by.set(key, { key, device: devices?.find((d) => d.id === key), groups: [g] })
    }
    return [...by.values()]
  }, [list, devices])
  const now = Date.now()
  const sorted = cases
    .map((c) => ({
      c,
      may: c.groups.some((g) => g.some((x) => mayLast(ending(x)))),
      ends: c.groups.map((g) => endingsOf(g, ending, now)).join('|'),
    }))
    .sort((a, b) => Number(b.may) - Number(a.may))

  const left = list.filter((x) => !leaving.has(x.event.id))
  const lasting = left.filter((x) => ending(x) === 'lasts')
  const dark = left.filter((x) => ['dark', 'unloaded'].includes(ending(x)))
  const over = left.filter((x) => ending(x) === 'over')

  /** The keyboard goes on to the next line, so that Enter alone works through the list. */
  const finish = useCallback(
    (ids: number[], from?: HTMLElement) => {
      const all = buttonsIn(box.current)
      // The second click of a double click, on a line that is on its way out already.
      if (from && !all.includes(from)) return
      const next = from && (all[all.indexOf(from) + 1] ?? all[all.indexOf(from) - 1])
      if (next) next.focus()
      // After the dialog is gone, which holds the keyboard as long as it is open.
      else requestAnimationFrame(() => box.current?.focus())
      seen(ids)
    },
    [seen],
  )
  /**
   * The line folds away at once, and the next one comes under the pointer. The second click of a double click
   * would mark an alarm there that nobody has read.
   */
  const onlyOnce = (e: MouseEvent) => {
    if (e.detail > 1 && (e.target as HTMLElement).closest('button')) e.stopPropagation()
  }
  const step = (e: KeyboardEvent) => {
    const by = { ArrowUp: -1, ArrowDown: 1 }[e.key]
    const all = buttonsIn(box.current)
    const at = all.indexOf(e.target as HTMLElement)
    if (!by || at < 0) return
    e.preventDefault()
    all[at + by]?.focus()
  }

  return (
    <section>
      {/* biome-ignore lint/a11y/noStaticElementInteractions: the buttons inside do the work, this only moves between them */}
      <div ref={box} tabIndex={-1} onKeyDown={step} onClickCapture={onlyOnce} className="group/waiting outline-none">
        <Heading
          actions={
            operator &&
            left.length > 1 && (
              <Button onClick={() => setAsking(true)}>
                <CheckCheck size={16} />
                {t('acknowledge_all')}
              </Button>
            )
          }
        >
          {t(left.length ? 'events_waiting' : waitingKey(0, missing))}
        </Heading>
        {!left.length && !missing && (
          <p className="max-w-prose text-ink-2">{t(filtered ? 'events_clear_here' : 'events_clear_p')}</p>
        )}
        {missing && <p className="max-w-prose text-ink-2">{t('events_missing')}</p>}
        {error && (
          <div className="mb-4">
            <ErrorNote error={error} />
          </div>
        )}
        <ul>
          {sorted.map(({ c, ends }) => (
            <CaseEntry key={c.key} c={c} ends={ends} leaving={leaving} onSeen={operator ? finish : undefined} />
          ))}
        </ul>
        {left.length > 0 && (
          <p className="mt-3 text-[13px] text-ink-3">
            {operator ? (
              <span className="opacity-0 transition-opacity group-has-[[data-seen]:focus-visible]/waiting:opacity-100">
                {t('events_keys')}
              </span>
            ) : (
              t('acknowledge_role')
            )}
          </p>
        )}
      </div>
      {asking && (
        <Modal
          title={t('acknowledge_all_h', { n: left.length })}
          onClose={() => setAsking(false)}
          footer={
            <>
              {over.length > 0 && over.length < left.length && (
                <Button
                  onClick={() => {
                    setAsking(false)
                    finish(over.map((x) => x.event.id))
                  }}
                >
                  {t('acknowledge_over', { n: over.length })}
                </Button>
              )}
              <Button
                variant="primary"
                onClick={() => {
                  setAsking(false)
                  finish(left.map((x) => x.event.id))
                }}
              >
                {t('acknowledge_all')}
              </Button>
            </>
          }
        >
          <p>{t('acknowledge_all_p')}</p>
          {lasting.length + dark.length > 0 && (
            <div className="mt-3 flex gap-2.5 rounded-xl bg-warn-soft px-4 py-3">
              <Mark c="warning" className="mt-[3px]" />
              <div>
                {lasting.length > 0 && <p>{t('acknowledge_lasting', { n: lasting.length })}</p>}
                {dark.length > 0 && <p>{t('acknowledge_dark', { n: dark.length })}</p>}
              </div>
            </div>
          )}
        </Modal>
      )}
    </section>
  )
}

/** What the entry of a device and each of its lines have in common. */
interface Common {
  /** Of each group, see `endingsOf`. */
  ends: string
  leaving: ReadonlySet<number>
  onSeen?: (ids: number[], from?: HTMLElement) => void
}
const isUnchanged = (a: Common, b: Common) => a.ends === b.ends && a.leaving === b.leaving && a.onSeen === b.onSeen

const CaseEntry = memo(
  CaseLines,
  (a, b) =>
    isUnchanged(a, b) &&
    a.c.device === b.c.device &&
    a.c.groups.length === b.c.groups.length &&
    a.c.groups.every((g, i) => isSame(g, b.c.groups[i]!)),
)

function CaseLines({ c: { key, device, groups }, ends, leaving, onSeen }: Common & { c: Case }) {
  const { t } = useI18n()
  const area = useAreas().data?.find((a) => a.id === device?.area_id)
  const status = useStatus(key)
  const endings = ends.split('|')
  const entry = useLibrary().byId.get(device?.model_id ?? '')
  const to = `/cihaz/${key}`
  const opening = useViewTransitionState(to)
  const left = groups.filter((g) => g.some((x) => !leaving.has(x.event.id)))
  const c = device ? shown(device, status) : 'none'
  return (
    <li className="seen-line" data-leaving={!left.length}>
      {/* What folds is cut at its edge: a little wider, so that the ring around a button is not. */}
      <div className="-mx-1.5 min-h-0 overflow-hidden px-1.5">
        <div className="grid grid-cols-[auto_minmax(0,1fr)] grid-rows-[auto_1fr] gap-x-4 gap-y-2 border-t border-line py-5 sm:gap-x-7 sm:py-6">
          {device && (
            <Link
              to={to}
              viewTransition
              aria-label={device.name}
              className="group relative grid h-18 w-20 place-items-center rounded-xl sm:row-span-2 sm:h-24 sm:w-34"
            >
              {ends.includes('lasts' satisfies Ending) && (
                <span aria-hidden="true" className={cx('case-halo', STATE_COLOR[c])} />
              )}
              <span
                className="relative transition-transform duration-300 group-hover:scale-105 max-sm:[zoom:0.6]"
                style={opening ? { viewTransitionName: `device-${key}` } : undefined}
              >
                <DeviceArt model={entry?.model} status={status ?? null} fit={{ w: 136, h: 96 }} />
              </span>
            </Link>
          )}
          <div className="col-start-2 flex min-h-8 min-w-0 flex-wrap items-center gap-x-3 gap-y-0.5 max-sm:content-center">
            <h3 className="text-base font-semibold max-sm:basis-full">
              {device ? (
                <Link to={to} viewTransition className="hover:underline">
                  {device.name}
                </Link>
              ) : (
                'OTCenter'
              )}
            </h3>
            <span className="text-[13px] text-ink-3 max-sm:basis-full">
              {[area?.name, device?.asset_tag].filter(Boolean).join(' · ')}
            </span>
            {device && (
              <span className="flex items-center gap-1.5 text-[13px] text-ink-3 sm:ml-auto">
                {t('now')}:
                <StateLabel c={c} />
              </span>
            )}
            {onSeen && left.length > 1 && (
              <Button small variant="quiet" className="max-sm:ml-auto" onClick={() => onSeen(idsOf(left))}>
                {t('acknowledge_these', { n: idsOf(left).length })}
              </Button>
            )}
          </div>
          <ul className="min-w-0 max-sm:col-span-2 sm:col-start-2">
            {groups.map((g, i) => (
              <Line key={g.at(-1)!.event.id} group={g} ends={endings[i]!} leaving={leaving} onSeen={onSeen} />
            ))}
          </ul>
        </div>
      </div>
    </li>
  )
}

const Line = memo(OneLine, (a, b) => isUnchanged(a, b) && isSame(a.group, b.group))

function OneLine({ group, ends, leaving, onSeen }: Common & { group: Group }) {
  const { t, event } = useI18n()
  const { range, length, repeated } = useSpans()
  const [newest] = group
  const e = newest.event
  const endings = endingsIn(ends)
  const mark = eventMark(e)
  const end = endings[0]!
  const gone = group.every((x) => leaving.has(x.event.id))
  const version = (e.data as { version?: string } | null)?.version
  return (
    <li id={`olay-${e.id}`} data-ids={group.map((x) => x.event.id).join(' ')} className="seen-line" data-leaving={gone}>
      <div className="-mx-1.5 min-h-0 overflow-hidden px-1.5">
        <div className="jump-mark flex items-start gap-3 rounded-lg py-1.5">
          <Mark c={mark} size={16} className="mt-0.5" />
          <div className="min-w-0 flex-1">
            <p className="font-medium break-words">
              {event(e)}
              {group.length > 1 && (
                <span className="ml-2 rounded-full bg-ink/8 px-2 py-0.5 text-xs font-semibold whitespace-nowrap tabular-nums">
                  {t('times_n', { n: group.length })}
                </span>
              )}
            </p>
            <p className="text-[13px] text-ink-2">
              <span className="tabular-nums">{range(newest)}</span>
              {end !== 'moment' && (
                <span className={cx(end === 'lasts' && cx('font-medium', STATE_COLOR[mark]))}>
                  {` · ${length(newest, end)}`}
                </span>
              )}
              {version && (
                <Link
                  to={`/cihaz/${e.device_id}/surum/${version}`}
                  viewTransition
                  className="ml-3 inline-flex items-center gap-1 font-medium text-ink hover:underline"
                >
                  {t('event_version')}
                  <ArrowRight size={13} />
                </Link>
              )}
            </p>
            <RecipeChange event={e} />
            {group.length > 1 && (
              <details className="text-[13px] text-ink-3">
                <summary className="w-fit py-1 hover:text-ink">{repeated(group)}</summary>
                <ul className="mb-2 max-h-56 columns-[15rem] overflow-y-auto tabular-nums">
                  {group.map((x, i) => (
                    <li key={x.event.id}>{[range(x), length(x, endings[i]!)].filter(Boolean).join(' · ')}</li>
                  ))}
                </ul>
              </details>
            )}
          </div>
          {onSeen && (
            <Button
              small
              data-seen
              className="px-3"
              aria-label={`${t('acknowledge')}: ${event(e)}`}
              onClick={(x) => onSeen(idsOf([group]), x.currentTarget)}
            >
              {t('acknowledge')}
            </Button>
          )}
        </div>
      </div>
    </li>
  )
}
