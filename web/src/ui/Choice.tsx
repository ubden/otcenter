import { Check, Search } from 'lucide-react'
import {
  type FocusEvent,
  type KeyboardEvent,
  memo,
  type ReactNode,
  useCallback,
  useEffect,
  useId,
  useLayoutEffect,
  useMemo,
  useRef,
  useState,
} from 'react'
import { useI18n } from '../i18n'
import { useStable } from '../pages/factory/useStable'
import { CONTROL, cx } from './base'
import { type Option, sought, standsAt } from './sought'

/** So many entries are drawn at once, and more when somebody goes further down. */
const PART = 60
const GAP = 6
const EDGE = 8

interface Props {
  /** What is chosen here. */
  label: string
  /** The choice as it stands on the button, for people who do not see it. */
  current: string
  value: string
  /** Called when the list opens, so that nobody pays for it before. It has to stay the same function. */
  options: () => Option[]
  /** What one can type, as an example inside the field. */
  hint: string
  onPick: (value: string) => void
}

/**
 * Chooses one of hundreds: the button shows the choice, and opens a field with the list below it. For
 * a few the list of the browser is simpler, see `MANY`.
 */
export function Choice({ className, children, ...rest }: Props & { className: string; children?: ReactNode }) {
  const [open, setOpen] = useState(false)
  const button = useRef<HTMLButtonElement>(null)
  /** Pressing the button closes the open list before the click is there, which must not open it again. */
  const wasOpen = useRef(false)
  const { label, current } = rest
  return (
    <>
      <button
        ref={button}
        type="button"
        aria-haspopup="dialog"
        aria-expanded={open}
        aria-label={`${label}: ${current}`}
        title={label}
        onPointerDown={() => {
          wasOpen.current = open
        }}
        // The keyboard clicks without a detail. What is remembered then is a press that was released elsewhere.
        onClick={(e) => setOpen(!open && !(e.detail && wasOpen.current))}
        className={className}
      >
        {children}
      </button>
      {open && (
        <List
          {...rest}
          button={button}
          onClose={(back) => {
            setOpen(false)
            if (back) button.current?.focus()
          }}
        />
      )}
    </>
  )
}

function List({
  label,
  value,
  options,
  hint,
  onPick,
  button,
  onClose,
}: Props & { button: { current: HTMLElement | null }; onClose: (back: boolean) => void }) {
  const { t } = useI18n()
  const id = useId()
  /** The name of an entry in the page, which may not have spaces. */
  const idOf = (o: Option) => `${id}-${o.value.replaceAll(' ', '-')}`
  const panel = useRef<HTMLDivElement>(null)
  const list = useRef<HTMLDivElement>(null)
  const all = useMemo(options, [options])
  const [q, setQ] = useState('')
  const found = useMemo(() => sought(all, q), [all, q])
  /** The value of the marked entry, or none for the first one. */
  const [marked, setMarked] = useState<string | undefined>(value)
  const at = standsAt(found, marked)
  const [part, setPart] = useState(at + PART)
  const active = found[at]
  /** The pointer chooses only when it moves, not when the list moves under it. */
  const byKey = useRef(true)
  const isSearch = !!q.trim()

  useLayoutEffect(() => {
    const el = panel.current
    if (!el) return
    // Where there is more room, beside the button and never over it.
    const place = () => {
      const from = button.current?.getBoundingClientRect()
      if (!from) return
      // The keyboard of a phone takes a part of the page.
      const below = (visualViewport?.height ?? innerHeight) - from.bottom - GAP - EDGE
      const above = from.top - GAP - EDGE
      const up = below < 260 && above > below
      el.style.maxHeight = `${Math.min(420, up ? above : below)}px`
      el.style.left = `${Math.max(EDGE, Math.min(from.left, innerWidth - el.offsetWidth - EDGE))}px`
      el.style.top = up ? 'auto' : `${from.bottom + GAP}px`
      el.style.bottom = up ? `${innerHeight - from.top + GAP}px` : 'auto'
    }
    el.showPopover()
    place()
    el.querySelector('input')?.focus({ preventScroll: true })
    addEventListener('resize', place)
    visualViewport?.addEventListener('resize', place)
    addEventListener('scroll', place, true)
    return () => {
      removeEventListener('resize', place)
      visualViewport?.removeEventListener('resize', place)
      removeEventListener('scroll', place, true)
    }
  }, [button])

  const name = active?.value
  const isFirst = useRef(true)
  // Also when the search is empty again and the list stands at the choice as before.
  useEffect(() => {
    if (!byKey.current || name === undefined) return
    // The choice as it is stands in the middle at first, with what is around it.
    const block = isFirst.current ? 'center' : 'nearest'
    isFirst.current = false
    list.current?.querySelector('[aria-selected=true]')?.scrollIntoView({ block })
  }, [name, isSearch])

  const pick = useStable((o: Option) => {
    onClose(true)
    if (o.value !== value) onPick(o.value)
  })
  const point = useCallback((o: Option) => {
    byKey.current = false
    setMarked(o.value)
  }, [])
  const onKey = (e: KeyboardEvent) => {
    const by = { ArrowDown: 1, ArrowUp: -1, PageDown: 8, PageUp: -8 }[e.key]
    if (by && found.length) {
      e.preventDefault()
      byKey.current = true
      const to = Math.max(0, Math.min(at + by, found.length - 1))
      setMarked(found[to]!.value)
      setPart((n) => Math.max(n, to + PART / 2))
    } else if (e.key === 'Enter') {
      e.preventDefault()
      if (active) pick(active)
    }
  }
  const leave = (e: FocusEvent) => {
    const to = e.relatedTarget as Node | null
    if (to && !panel.current?.contains(to) && to !== button.current) onClose(false)
  }

  return (
    <div
      ref={panel}
      role="dialog"
      popover="auto"
      aria-label={label}
      // The browser closes it on Escape and on a click outside. The focus stays where the click has put it.
      onToggle={(e) => {
        if (e.newState !== 'closed') return
        const now = document.activeElement
        onClose(!now || now === document.body || !!panel.current?.contains(now))
      }}
      onBlur={leave}
      className="fixed inset-auto m-0 w-[min(400px,calc(100vw-16px))] flex-col overflow-hidden rounded-xl border border-line bg-panel text-ink shadow-pop open:flex"
    >
      <span className="relative flex shrink-0 items-center border-b border-line p-1.5">
        <Search size={15} className="pointer-events-none absolute left-4.5 text-ink-3" aria-hidden="true" />
        <input
          type="search"
          role="combobox"
          aria-expanded="true"
          aria-controls={`${id}-list`}
          aria-activedescendant={active && idOf(active)}
          aria-autocomplete="list"
          aria-label={hint}
          placeholder={hint}
          value={q}
          spellCheck={false}
          autoComplete="off"
          onChange={(e) => {
            byKey.current = true
            const next = e.target.value
            // Without a search the list stands at the choice again.
            const own = next.trim() ? undefined : value
            setQ(next)
            setMarked(own)
            setPart(standsAt(all, own) + PART)
            list.current?.scrollTo({ top: 0 })
          }}
          onKeyDown={onKey}
          className={cx(CONTROL, 'w-full pl-8.5 [&::-webkit-search-cancel-button]:hidden')}
        />
      </span>
      <div
        ref={list}
        id={`${id}-list`}
        role="listbox"
        tabIndex={-1}
        aria-label={label}
        onScroll={({ currentTarget: el }) => {
          if (el.scrollTop + el.clientHeight * 2 > el.scrollHeight && part < found.length) setPart(part + PART)
        }}
        className="min-h-0 flex-1 overflow-y-auto overscroll-contain p-1"
      >
        {found.slice(0, part).map((o, i) => (
          <Entry
            key={o.value}
            o={o}
            id={idOf(o)}
            at={i}
            of={found.length}
            isActive={o === active}
            isChosen={o.value === value}
            isSearch={isSearch}
            onPoint={point}
            onPick={pick}
          />
        ))}
      </div>
      <p role="status" className={found.length ? 'sr-only' : 'px-3.5 pt-1 pb-4 text-ink-2 [overflow-wrap:anywhere]'}>
        {found.length ? isSearch && t('choice_n', { n: found.length }) : t('search_empty', { q: q.trim() })}
      </p>
    </div>
  )
}

interface EntryProps {
  o: Option
  id: string
  at: number
  of: number
  isActive: boolean
  isChosen: boolean
  isSearch: boolean
  onPoint: (o: Option) => void
  onPick: (o: Option) => void
}

const Entry = memo(({ o, id, at, of, isActive, isChosen, isSearch, onPoint, onPick }: EntryProps) => {
  const sub = [o.sub, isSearch && o.inside].filter(Boolean).join(' · ')
  return (
    // The field keeps the focus, and says which entry is meant.
    <button
      type="button"
      role="option"
      id={id}
      aria-selected={isActive}
      aria-current={isChosen || undefined}
      aria-setsize={of}
      aria-posinset={at + 1}
      tabIndex={-1}
      onPointerMove={() => isActive || onPoint(o)}
      onClick={() => onPick(o)}
      className={cx(
        'flex w-full items-center gap-2 rounded-lg px-2.5 py-1.5 text-left',
        isActive && 'bg-raised',
        (o.strong || isChosen) && 'font-semibold',
      )}
      style={o.depth && !isSearch ? { paddingLeft: 10 + o.depth * 16 } : undefined}
    >
      <span className="min-w-0 flex-1 truncate">
        {o.label}
        {sub && <span className="ml-2 text-[13px] font-normal text-ink-3">{sub}</span>}
      </span>
      {isChosen && <Check size={15} className="shrink-0 text-ink-2" aria-hidden="true" />}
    </button>
  )
})
