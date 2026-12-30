import { Minus, Plus } from 'lucide-react'
import { useEffect, useMemo, useRef, useState } from 'react'
import type { Element, Rung } from '../../api/types'
import { rungMarks } from '../../ui/diff'
import { RungDrawing } from '../../ui/ladder'
import { cx, Mark, SMALL_PRIMARY } from '../ui'
import { useWords, type Words } from '../words'
import { Art, piece, Section, useRoom } from './parts'

interface Program {
  seconds: number
  /** The contact that keeps the valve shut while the cover is open. */
  guard: boolean
}
const FIRST: Program = { seconds: 5, guard: true }
const same = (a: Program, b: Program) => a.seconds === b.seconds && a.guard === b.guard

function rungOf({ seconds, guard }: Program, tags: Words['history']['tags'], comment: string): Rung {
  const contact = (name: string, shape: 'open' | 'closed'): Element => ({
    type: 'instruction',
    op: shape === 'open' ? 'NO' : 'NC',
    args: [name],
    shape,
  })
  const series: Element[] = [
    contact(tags.stop, 'closed'),
    ...(guard ? [contact(tags.cover, 'open')] : []),
    contact(tags.bottle, 'open'),
    { type: 'instruction', op: 'TP', args: [tags.timer, `PT := T#${seconds}s`], shape: 'box' },
    { type: 'instruction', op: 'OUT', args: [tags.valve], shape: 'coil' },
  ]
  return { comment, text: `${comment}: T#${seconds}s${guard ? `, ${tags.cover}` : ''}`, series }
}

/** Somebody changes the program without telling OTCenter. The visitor is that somebody. */
export function HistoryScene() {
  const w = useWords().history
  const [draft, setDraft] = useState<Program>({ seconds: 7, guard: true })
  const [plc, setPlc] = useState(FIRST)
  const [versions, setVersions] = useState([FIRST])
  const [looking, setLooking] = useState(false)
  const timer = useRef(0)
  useEffect(() => () => clearTimeout(timer.current), [])

  const load = () => {
    setPlc(draft)
    setLooking(true)
    clearTimeout(timer.current)
    timer.current = window.setTimeout(() => {
      setLooking(false)
      setVersions((old) => (same(old.at(-1)!, draft) ? old : [...old, draft]))
    }, 1500)
  }
  const unchanged = same(plc, draft)
  const now = versions.at(-1)!
  const before = versions.at(-2)
  const cpu = piece('siemens.s7-1500.cpu-1516-3').model

  return (
    <Section title={w.title} lead={w.lead} className="bg-panel">
      <div className="isolate mt-12 grid grid-cols-1 gap-x-10 sm:mt-16 lg:grid-cols-[168px_minmax(0,1fr)]">
        <div className="relative max-lg:order-2 max-lg:flex max-lg:flex-col max-lg:items-center lg:row-span-2">
          <span aria-hidden="true" className="site-lane lg:hidden" />
          <span className="lg:absolute lg:top-1/2 lg:left-0 lg:-translate-y-1/2">
            <span className="site-lift block max-lg:hidden">
              <Art model={cpu} scale={2.1} />
            </span>
            <span className="site-lift block lg:hidden">
              <Art model={cpu} scale={0.86} />
            </span>
          </span>
          <span aria-hidden="true" className="site-lane lg:hidden" />
          <span aria-hidden="true" className="site-arm max-lg:hidden" />
        </div>

        <div className="rounded-2xl border border-line-strong max-lg:order-1">
          <div className="flex flex-wrap items-baseline justify-between gap-x-6 px-5 pt-4 sm:px-6">
            <h3 className="text-[17px] font-semibold">{w.engineer}</h3>
            <p className="text-sm text-ink-3">{w.engineerHint}</p>
          </div>
          <Ladder rung={rungOf(draft, w.tags, w.rung)} />
          <div className="flex flex-wrap items-center gap-x-7 gap-y-4 border-t border-line px-5 py-4 sm:px-6">
            <div className="flex items-center gap-2.5">
              <span className="text-sm text-ink-2">{w.time}</span>
              <span className="flex items-center rounded-full bg-ink/8 p-1">
                <Step
                  label={w.shorter}
                  off={draft.seconds <= 1}
                  onClick={() => setDraft({ ...draft, seconds: draft.seconds - 1 })}
                >
                  <Minus size={15} />
                </Step>
                <span className="w-11 text-center font-semibold tabular-nums">{draft.seconds} s</span>
                <Step
                  label={w.longer}
                  off={draft.seconds >= 20}
                  onClick={() => setDraft({ ...draft, seconds: draft.seconds + 1 })}
                >
                  <Plus size={15} />
                </Step>
              </span>
            </div>
            <label className="flex cursor-pointer items-center gap-2.5 text-sm text-ink-2">
              <input
                type="checkbox"
                className="site-switch"
                checked={draft.guard}
                onChange={(e) => setDraft({ ...draft, guard: e.target.checked })}
              />
              {w.guard}
            </label>
            <span className="ml-auto flex items-center gap-4">
              {unchanged && <span className="text-sm text-ink-3">{w.same}</span>}
              <button
                type="button"
                className={SMALL_PRIMARY}
                aria-disabled={unchanged || looking}
                onClick={() => unchanged || looking || load()}
              >
                {w.load}
              </button>
            </span>
          </div>
        </div>

        <div className="max-lg:order-3 lg:mt-10">
          <div className="grid gap-x-10 gap-y-6 rounded-2xl bg-sheet p-5 sm:p-6 xl:grid-cols-[270px_minmax(0,1fr)]">
            <div>
              <h3 className="text-[17px] font-semibold">{w.otc}</h3>
              <ol className="mt-4 flex flex-col" aria-live="polite">
                {looking && (
                  <li className="site-version text-sm text-ink-2">
                    <Mark state="waiting" size={15} />
                    <span>{w.looking}</span>
                  </li>
                )}
                {versions
                  .map((p, i) => ({ p, v: i + 1 }))
                  .slice(-4)
                  .reverse()
                  .map(({ p, v }) => {
                    const twin = versions.slice(0, v - 1).findIndex((x) => same(x, p)) + 1
                    return (
                      <li key={v} className={cx('site-version', v === versions.length && v > 1 && 'site-line')}>
                        <Mark state={v > 1 ? 'warning' : 'ok'} size={15} />
                        <span className="min-w-0">
                          <span className="block leading-snug font-medium">
                            {v === 1 ? w.first : twin ? w.returned(v, twin) : w.changed(v)}
                          </span>
                          {v > 1 && <span className="block text-[13px] text-ink-3">{w.unknown}</span>}
                        </span>
                      </li>
                    )
                  })}
              </ol>
            </div>
            <div className="min-w-0">
              {before ? (
                <Difference key={versions.length} before={before} after={now} v={versions.length} />
              ) : (
                <p className="hatched-quiet grid min-h-60 place-items-center rounded-xl px-8 text-center text-ink-2">
                  {w.nothing}
                </p>
              )}
            </div>
          </div>
          <p className="mt-4 text-[13px] text-ink-3">{w.note}</p>
        </div>
      </div>
    </Section>
  )
}

function Step({
  label,
  off,
  onClick,
  children,
}: {
  label: string
  off: boolean
  onClick: () => void
  children: React.ReactNode
}) {
  return (
    <button
      type="button"
      aria-label={label}
      disabled={off}
      onClick={onClick}
      className="grid size-8 place-items-center rounded-full bg-panel transition-colors hover:bg-ink hover:text-panel disabled:opacity-40"
    >
      {children}
    </button>
  )
}

function Ladder({ rung }: { rung: Rung }) {
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  return (
    <div className="ladder mx-5 my-5 border-x-2 border-ink-2 sm:mx-6">
      <div ref={box} className="overflow-x-auto py-2">
        {room > 0 && <RungDrawing rung={rung} room={room} />}
      </div>
    </div>
  )
}

function Difference({ before, after, v }: { before: Program; after: Program; v: number }) {
  const w = useWords().history
  const box = useRef<HTMLDivElement>(null)
  const room = useRoom(box)
  const [a, b, marks] = useMemo(() => {
    const [a, b] = [rungOf(before, w.tags, w.rung), rungOf(after, w.tags, w.rung)]
    return [a, b, rungMarks(a, b)] as const
  }, [before, after, w])
  return (
    <div className="site-line overflow-hidden rounded-xl border border-line">
      {(
        [
          ['removed', a, marks[0], w.before, v - 1],
          ['added', b, marks[1], w.after, v],
        ] as const
      ).map(([tone, rung, mark, word, number]) => (
        <div key={tone} className="rung-half border-line not-first:border-t" data-tone={tone}>
          <p className="flex items-center gap-2 px-4 pt-3 text-[13px] font-medium">
            <span className={cx('font-mono text-base leading-none', tone === 'added' ? 'text-add' : 'text-del')}>
              {tone === 'added' ? '+' : '−'}
            </span>
            {word}
            <span className="text-ink-3">v{number}</span>
          </p>
          <div className="ladder mx-4 mb-3 border-x-2 border-ink-2">
            <div ref={tone === 'removed' ? box : undefined} className="overflow-x-auto py-1">
              {room > 0 && <RungDrawing rung={rung} room={room} marks={mark} tone={tone} />}
            </div>
          </div>
        </div>
      ))}
    </div>
  )
}
