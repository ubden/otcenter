import { type PointerEvent, useCallback, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { useCopied } from '../../../api/copies'
import type { Device, Stream, Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx } from '../../../ui/base'
import { jumpTo } from '../../log/jump'
import { useMoments } from '../../log/time'
import { CompareDock } from './CompareDock'
import { type Choice, Entry, laneOf, lanesWidth } from './Entry'
import { LifeStrip } from './LifeStrip'
import { cut, listedWith, type Moment, momentsOf, PART, type Period, type Places, periodsOf } from './life'
import { MAP_WIDTH } from './PartMap'
import { Reading } from './Reading'

/** The versions as the story of the program, newest first. */
export function Story({
  device,
  versions,
  places,
  reads,
  onLoad,
}: {
  device: Device
  versions: Version[]
  places: Record<Stream, Places | undefined>
  reads: boolean
  onLoad: ((v: Version) => void) | undefined
}) {
  const { t } = useI18n()
  const moments = useMemo(() => momentsOf(versions), [versions])
  const periods = useMemo(() => periodsOf(moments), [moments])
  const [listed, setListed] = useState({ from: 0, to: PART })
  const [chosen, setChosen] = useState<string[]>([])
  const wanted = useRef<string>(undefined)
  const copied = useCopied(device.id)
  // The same objects each time, or every version would be drawn again with each step.
  const seconds = useMemo(() => new Map(versions.map((v) => [v.id, copied?.(v.id)])), [versions, copied])
  const streams = useMemo(
    () => (['device', 'project'] as const).filter((s) => versions.some((v) => v.stream === s)),
    [versions],
  )
  const both = streams.length > 1
  const ends = useMemo(() => new Map(streams.map((s) => [s, endsOf(moments, s)])), [moments, streams])

  const choose = useCallback(
    (id: string) => setChosen((old) => (old.includes(id) ? old.filter((x) => x !== id) : [...old.slice(-1), id])),
    [],
  )
  const clear = useCallback(() => setChosen([]), [])
  const pair = moments.filter((m) => chosen.includes(m.v.id)).map((m) => m.v)
  const [newer, older] = pair
  const choiceOf = ({ v }: Moment): Choice => {
    if (!newer) return undefined
    if (v.stream !== newer.stream) return 'other'
    if (chosen.includes(v.id)) return !older ? 'alone' : v === newer ? 'newer' : 'older'
    return older && v.number < newer.number && v.number > older.number ? 'between' : undefined
  }

  const goTo = useCallback(
    (m: Moment) => {
      wanted.current = `v${m.v.number}`
      setListed((now) => listedWith(moments.indexOf(m), now))
    },
    [moments],
  )
  useLayoutEffect(() => {
    const el = wanted.current && document.getElementById(wanted.current)
    if (!el) return
    wanted.current = undefined
    jumpTo(el)
  })

  /** Whether the line of a stream crosses the place above the version at `index`. */
  const crosses = (s: Stream, index: number) => {
    const [newest, oldest] = ends.get(s) ?? [0, -1]
    return oldest >= index && (s === 'device' || newest < index)
  }
  let index = listed.from
  return (
    <section aria-label={t('versions')}>
      {moments.length > 1 && <LifeStrip moments={moments} streams={streams} chosen={chosen} onPick={goTo} />}
      <PlaceTip className={cx(moments.length > 1 && 'mt-6')}>
        {!onLoad && streams.some((s) => (places[s]?.keys.length ?? 0) > 1) && moments.length > 1 && (
          <p className="mr-3 ml-auto text-[13px] text-ink-2 max-md:hidden" style={{ width: MAP_WIDTH }}>
            {t('parts')}
          </p>
        )}
        {listed.from > 0 && (
          <Button
            className="mb-4 ml-14"
            onClick={() => setListed(({ from, to }) => ({ from: Math.max(0, from - PART), to }))}
          >
            {t('newer_versions', { n: listed.from })}
          </Button>
        )}
        {!listed.from && (reads || streams.includes('device')) && (
          <Reading device={device} lane={laneOf('device', both)} indent={lanesWidth(both)} />
        )}
        {cut(periods, listed).map((p) => {
          const first = index
          index += p.list.length
          return (
            <section key={p.key} aria-labelledby={`period-${p.key}`}>
              <h3 id={`period-${p.key}`} className="sticky top-0 z-10 flex h-9 items-center bg-sheet">
                <span aria-hidden="true" className="relative h-full shrink-0" style={{ width: lanesWidth(both) }}>
                  {streams.map(
                    (s) =>
                      crosses(s, first) && (
                        <span
                          key={s}
                          className="absolute inset-y-0 w-0.5 -translate-x-1/2 bg-line-strong"
                          style={{ left: laneOf(s, both) }}
                        />
                      ),
                  )}
                </span>
                <PeriodName p={p} />
              </h3>
              <ol>
                {p.list.map((m, i) => (
                  <Entry
                    key={m.v.id}
                    m={m}
                    places={places[m.v.stream]}
                    both={both}
                    dated={p.unit === 'month'}
                    passing={both && crosses(m.v.stream === 'device' ? 'project' : 'device', first + i)}
                    newest={ends.get(m.v.stream)?.[0] === first + i}
                    choice={choiceOf(m)}
                    onChoose={choose}
                    onLoad={onLoad}
                    second={seconds.get(m.v.id)}
                  />
                ))}
              </ol>
            </section>
          )
        })}
      </PlaceTip>
      {listed.to < moments.length && (
        <Button className="mt-4 ml-14" onClick={() => setListed(({ from, to }) => ({ from, to: to + PART }))}>
          {t('older_versions', { n: moments.length - listed.to })}
        </Button>
      )}
      {newer && <CompareDock pair={older ? [older, newer] : [newer]} places={places[newer.stream]} onClear={clear} />}
    </section>
  )
}

/** Where the newest and the oldest version of a stream stand in the list. */
const endsOf = (moments: Moment[], s: Stream): [number, number] => [
  moments.findIndex((m) => m.v.stream === s),
  moments.findLastIndex((m) => m.v.stream === s),
]

function PeriodName({ p }: { p: Period }) {
  const { locale } = useI18n()
  const { dayName } = useMoments()
  const [name, rest] =
    p.unit === 'day' ? dayName(p.at) : [new Date(p.at).toLocaleDateString(locale, { month: 'long', year: 'numeric' })]
  return (
    <span className="pl-3 font-semibold">
      {name} {rest && <span className="ml-1 text-[13px] font-normal text-ink-3">{rest}</span>}
    </span>
  )
}

/** Names the place of the program under the pointer, and shows its column in every version. */
function PlaceTip({ children, className }: { children: React.ReactNode; className?: string }) {
  const { t } = useI18n()
  const [tip, setTip] = useState<{ names: string; column: string; times: number; x: number; y: number }>()
  const find = (e: PointerEvent<HTMLDivElement>) => {
    const el = (e.target as Element).closest<SVGElement>('[data-places]')
    const [names, column] = [el?.dataset.places, el?.dataset.column]
    if (!el || !names || !column) return setTip(undefined)
    if (tip?.names === names && tip.column === column) return
    const own = e.currentTarget.getBoundingClientRect()
    const box = el.getBoundingClientRect()
    setTip({
      names,
      column,
      times: e.currentTarget.querySelectorAll(`[data-column="${column}"]`).length,
      x: own.right - box.right,
      y: box.top - own.top,
    })
  }
  return (
    <div className={cx('place-tips relative', className)} onPointerOver={find} onPointerLeave={() => setTip(undefined)}>
      {children}
      {tip && (
        <>
          <style>{`.place-tips [data-column="${tip.column}"] { fill: var(--accent); stroke: var(--accent); }`}</style>
          <p
            className="pointer-events-none absolute z-20 w-max max-w-72 -translate-y-full rounded-xl border border-line bg-panel px-3 py-2 text-[13px] shadow-pop"
            style={{ right: Math.max(0, tip.x - 24), top: tip.y - 8 }}
          >
            <span className="block font-semibold break-words">{tip.names}</span>
            <span className="block text-ink-2">{t('place_times', { n: tip.times })}</span>
          </p>
        </>
      )}
    </div>
  )
}
