import { CornerDownLeft, Search } from 'lucide-react'
import { type KeyboardEvent, type ReactNode, useCallback, useEffect, useRef, useState } from 'react'
import { useRetry } from '../api/queries'
import { useI18n } from '../i18n'
import { DeviceForm } from '../pages/device/DeviceForm'
import { cx, ErrorNote, Loading, useShown } from './base'
import { DeviceArt, Mark } from './device'
import { Preview } from './palette/Preview'
import { pieces } from './palette/pieces'
import { type Found, type Result, useRecent, useResults } from './palette/useResults'

/** Finds devices, areas, models and pages, and does what one would otherwise open a page for. */
export function Palette({ onClose }: { onClose: () => void }) {
  const [adding, setAdding] = useState(false)
  const add = useCallback(() => setAdding(true), [])
  return adding ? <DeviceForm onClose={onClose} /> : <SearchDialog onAdd={add} onClose={onClose} />
}

function SearchDialog({ onAdd, onClose }: { onAdd: () => void; onClose: () => void }) {
  const { t } = useI18n()
  const [q, setQ] = useState('')
  const [at, setAt] = useState(0)
  const { groups, ready, error } = useResults(q, onAdd)
  const remember = useRecent((s) => s.add)
  const retry = useRetry()
  const dialog = useRef<HTMLDialogElement>(null)
  const list = useRef<HTMLDivElement>(null)
  /** The pointer chooses only when it moves, not when the list moves under it. */
  const byKey = useRef(false)
  const all = groups.flatMap((g) => g.list)
  const chosen = all[Math.min(at, all.length - 1)]

  useShown(dialog)
  // Not whenever its state is told anew: meanwhile somebody may look at another part of the list.
  const name = chosen?.id
  useEffect(() => {
    if (byKey.current && name) document.getElementById(`pal-${name}`)?.scrollIntoView({ block: 'nearest' })
  }, [name])

  const run = (r: Found) => {
    remember(r.id)
    // The form for a new device takes the place of the search.
    if (r.run !== onAdd) onClose()
    r.run()
  }
  const move = (to: number) => {
    byKey.current = true
    setAt((to + all.length) % all.length)
  }
  const onKey = (e: KeyboardEvent) => {
    const step = { ArrowDown: 1, ArrowUp: -1 }[e.key]
    if (step && all.length) {
      e.preventDefault()
      // The first group has to come into view with its name.
      if (at + step === 0) list.current?.scrollTo({ top: 0 })
      move(at + step)
    } else if (e.key === 'Enter' && chosen) {
      e.preventDefault()
      run(chosen)
    }
  }

  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: Escape closes the dialog
    <dialog
      ref={dialog}
      onCancel={(e) => {
        e.preventDefault()
        onClose()
      }}
      onClick={(e) => e.target === dialog.current && onClose()}
      aria-label={t('search')}
      className="dialog mx-auto mt-2 h-[min(calc(100dvh-16px),620px)] w-[min(calc(100vw-16px),640px)] max-w-none md:mt-[max(8px,9dvh)] overflow-hidden rounded-[20px] border border-line bg-panel text-ink shadow-pop open:flex lg:w-[min(94vw,980px)]"
    >
      <div className="flex min-w-0 flex-1 flex-col">
        <div className="flex shrink-0 items-center gap-3 border-b border-line px-5">
          <Search size={19} className="text-ink-3" />
          <input
            autoFocus
            role="combobox"
            aria-expanded="true"
            aria-controls="pal-list"
            aria-activedescendant={chosen && `pal-${chosen.id}`}
            aria-autocomplete="list"
            aria-label={t('search_hint')}
            value={q}
            onChange={(e) => {
              setQ(e.target.value)
              setAt(0)
              list.current?.scrollTo({ top: 0 })
            }}
            onKeyDown={onKey}
            placeholder={t('search_hint')}
            spellCheck={false}
            className="h-15 min-w-0 flex-1 bg-transparent text-[17px] outline-none placeholder:text-ink-3"
          />
          <button
            type="button"
            onClick={onClose}
            className="h-8 rounded-lg px-2 text-[13px] text-ink-2 transition-colors hover:bg-raised md:hidden"
          >
            {t('close')}
          </button>
        </div>
        <div
          ref={list}
          id="pal-list"
          role="listbox"
          tabIndex={-1}
          aria-label={t('search')}
          className="min-h-0 flex-1 overflow-y-auto p-2 pb-3"
        >
          {error ? (
            <ErrorNote error={error} onRetry={retry} />
          ) : (
            groups.map((g) => (
              // biome-ignore lint/a11y/useSemanticElements: a list box knows groups only by their role
              <div key={g.name} role="group" aria-labelledby={`pal-g-${g.name}`}>
                <p id={`pal-g-${g.name}`} className="px-3 pt-3 pb-1.5 text-[13px] text-ink-3">
                  {t(g.name)}
                </p>
                {g.list.map((r) => (
                  <Row
                    key={r.id}
                    r={r}
                    q={q}
                    on={r === chosen}
                    onPoint={() => {
                      byKey.current = false
                      setAt(all.indexOf(r))
                    }}
                    onRun={() => run(r)}
                  />
                ))}
              </div>
            ))
          )}
          {!error &&
            !all.length &&
            (ready ? (
              <div role="status" className="px-6 py-14 text-center text-balance">
                <p className="font-medium [overflow-wrap:anywhere]">{t('search_empty', { q })}</p>
                <p className="mt-1.5 text-[13px] text-ink-2">{t('pal_nothing_p')}</p>
              </div>
            ) : (
              <Loading />
            ))}
        </div>
        <footer className="flex shrink-0 items-center gap-5 border-t border-line px-5 py-2.5 text-[13px] text-ink-3 max-md:hidden">
          <Key hint={t('pal_move')}>↑ ↓</Key>
          <Key hint={t('pal_open')}>
            <CornerDownLeft size={13} />
          </Key>
          <Key hint={t('close')}>Esc</Key>
          <span className="ml-auto">
            <Key hint={t('pal_everywhere')}>Ctrl K</Key>
          </span>
        </footer>
      </div>
      <Preview result={chosen} onRun={run} />
    </dialog>
  )
}

const Key = ({ hint, children }: { hint: string; children: ReactNode }) => (
  <span className="inline-flex items-center gap-1.5">
    <kbd className="inline-grid h-5.5 min-w-5.5 place-items-center rounded-md border border-line-strong px-1.5 font-mono text-[11px] text-ink-2">
      {children}
    </kbd>
    {hint}
  </span>
)

interface RowProps {
  r: Result
  q: string
  on: boolean
  onPoint: () => void
  onRun: () => void
}

function Row({ r, q, on, onPoint, onRun }: RowProps) {
  const model = (r.device?.entry ?? r.entry)?.model
  const Icon = r.icon
  return (
    <button
      type="button"
      id={`pal-${r.id}`}
      role="option"
      aria-selected={on}
      tabIndex={-1}
      onClick={onRun}
      onPointerMove={() => on || onPoint()}
      className={cx(
        'flex w-full items-center gap-3.5 rounded-xl px-3 py-1.5 text-left transition-colors',
        on && 'bg-raised',
      )}
    >
      <span aria-hidden="true" className="grid h-10 w-13 shrink-0 place-items-center">
        {Icon ? (
          <Icon size={18} strokeWidth={1.8} className="text-ink-2" />
        ) : model ? (
          <DeviceArt model={model} status={r.device ? (r.device.s ?? null) : undefined} fit={{ w: 52, h: 40 }} />
        ) : (
          // An area is a piece of rail.
          <span className="din-rail h-4 w-11" />
        )}
      </span>
      <span className="min-w-0 flex-1">
        <span className="block truncate font-medium">
          <Marked text={r.title} q={q} />
        </span>
        {r.sub && (
          <span className="block truncate text-[13px] text-ink-3">
            <Marked text={r.sub} q={q} />
          </span>
        )}
      </span>
      {r.device && <Mark c={r.device.c} />}
    </button>
  )
}

function Marked({ text, q }: { text: string; q: string }) {
  return pieces(text, q).map((p, i) =>
    p.hit ? (
      <mark key={i} className="bg-transparent font-semibold text-accent">
        {p.text}
      </mark>
    ) : (
      p.text
    ),
  )
}
