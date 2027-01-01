import { ArrowRight, Check, RotateCw, Search, X } from 'lucide-react'
import {
  type ButtonHTMLAttributes,
  type ComponentProps,
  createContext,
  type KeyboardEvent,
  type MouseEvent,
  type MouseEventHandler,
  type ReactNode,
  type RefObject,
  type SelectHTMLAttributes,
  useContext,
  useEffect,
  useId,
  useLayoutEffect,
  useRef,
  useState,
} from 'react'
import { Link } from 'react-router'
import { ApiError } from '../api/client'
import { useI18n } from '../i18n'

export const cx = (...parts: (string | false | null | undefined)[]) => parts.filter(Boolean).join(' ')

const VARIANTS = {
  primary: 'bg-ink text-panel hover:bg-ink/88',
  plain: 'bg-panel text-ink border border-line shadow-panel hover:border-line-strong',
  quiet: 'text-ink-2 hover:bg-raised hover:text-ink',
  danger: 'bg-fault text-white hover:brightness-110 dark:text-[#2a0b09]',
}

/** For a link that stands among buttons. */
export const buttonLook = (variant: keyof typeof VARIANTS = 'plain', small = false) =>
  cx(
    'inline-flex shrink-0 items-center justify-center gap-1.5 rounded-[10px] font-medium whitespace-nowrap transition-[color,background-color,border-color,transform] active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-50 aria-disabled:cursor-progress aria-disabled:opacity-50',
    small ? 'h-8 px-2.5 text-[13px]' : 'h-9 px-3.5',
    VARIANTS[variant],
  )

interface ButtonProps extends ComponentProps<'button'> {
  variant?: keyof typeof VARIANTS
  small?: boolean
  busy?: boolean
}

/** While a button works it only stops listening: `disabled` would throw the keyboard out of its place. */
export const working = (busy: boolean | undefined, onClick?: MouseEventHandler<HTMLButtonElement>) => ({
  'aria-disabled': busy || undefined,
  onClick: busy ? (e: MouseEvent<HTMLButtonElement>) => e.preventDefault() : onClick,
})

export function Button({ variant, small, busy, className, children, onClick, ...rest }: ButtonProps) {
  return (
    <button
      type="button"
      aria-busy={busy || undefined}
      className={cx(buttonLook(variant, small), className)}
      {...working(busy, onClick)}
      {...rest}
    >
      {children}
    </button>
  )
}

/** A button that shows only an icon; `label` is its name for everyone. */
export function IconButton({ label, className, ...rest }: Omit<ButtonProps, 'variant'> & { label: string }) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      className={cx(
        'inline-grid size-8 shrink-0 place-items-center rounded-[9px] transition-colors text-ink-2 hover:bg-raised hover:text-ink disabled:opacity-40',
        className,
      )}
      {...rest}
    />
  )
}

/** Ties a control to the label and the text of its field. */
const FieldLinks = createContext<{ id?: string; 'aria-describedby'?: string; 'aria-invalid'?: true }>({})

export function Field({
  label,
  hint,
  error,
  children,
  className,
}: {
  label: string
  hint?: ReactNode
  error?: string
  children: ReactNode
  className?: string
}) {
  const id = useId()
  const note = `${id}note`
  const links = {
    id,
    'aria-describedby': error || hint ? note : undefined,
    'aria-invalid': error ? (true as const) : undefined,
  }
  return (
    <div className={cx('flex min-w-0 flex-col gap-1', className)}>
      <label htmlFor={id} className="text-[13px] font-medium text-ink-2">
        {label}
      </label>
      <FieldLinks value={links}>{children}</FieldLinks>
      {error ? (
        <p id={note} className="text-[13px] text-fault" role="alert">
          {error}
        </p>
      ) : (
        hint && (
          <p id={note} className="text-[13px] text-ink-3">
            {hint}
          </p>
        )
      )}
    </div>
  )
}

export const CONTROL =
  'h-9 min-w-0 rounded-[10px] border border-line-strong bg-panel px-2.5 text-ink placeholder:text-ink-3 focus-visible:outline-offset-0 disabled:opacity-60'

/** Fields fill their row unless the caller gives them a width. */
const width = (className = '') => (/(^|\s)w-/.test(className) ? '' : 'w-full')

export function Input({ className, ...rest }: ComponentProps<'input'>) {
  return <input {...useContext(FieldLinks)} className={cx(CONTROL, width(className), className)} {...rest} />
}

export function Select({ className, ...rest }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select {...useContext(FieldLinks)} className={cx(CONTROL, width(className), className)} {...rest} />
}

export function TextArea({ className, ...rest }: ComponentProps<'textarea'>) {
  return (
    <textarea
      {...useContext(FieldLinks)}
      className={cx(CONTROL, 'h-auto min-h-20 resize-y py-2', width(className), className)}
      {...rest}
    />
  )
}

/** Text field for searching; Escape empties it. */
export function SearchInput({
  value,
  onChange,
  placeholder,
  className,
}: {
  value: string
  onChange: (v: string) => void
  placeholder: string
  className?: string
}) {
  const { t } = useI18n()
  return (
    <span className={cx('relative inline-flex min-w-0 items-center', width(className), className)}>
      <Search size={15} className="pointer-events-none absolute left-3 text-ink-3" aria-hidden="true" />
      <input
        type="search"
        value={value}
        aria-label={placeholder}
        placeholder={placeholder}
        onChange={(e) => onChange(e.target.value)}
        onKeyDown={(e) => {
          if (e.key !== 'Escape' || !value) return
          e.preventDefault()
          e.stopPropagation()
          onChange('')
        }}
        className={cx(CONTROL, 'w-full pr-8 pl-8.5 [&::-webkit-search-cancel-button]:hidden')}
      />
      {value && (
        <button
          type="button"
          aria-label={t('clear')}
          onClick={() => onChange('')}
          className="absolute right-0.5 grid size-8 place-items-center rounded-lg text-ink-3 hover:bg-raised hover:text-ink"
        >
          <X size={14} />
        </button>
      )}
    </span>
  )
}

/** A filter that is on or off, with the number of things it would show. */
export function Chip({
  on,
  onClick,
  count,
  children,
}: {
  on: boolean
  onClick: () => void
  count?: number
  children: ReactNode
}) {
  return (
    <button
      type="button"
      aria-pressed={on}
      onClick={onClick}
      className={cx(
        'inline-flex h-8 shrink-0 items-center gap-1.5 rounded-full px-3 text-[13px] font-medium whitespace-nowrap transition-colors',
        on ? 'bg-ink text-panel' : 'bg-ink/6 text-ink-2 hover:bg-ink/11 hover:text-ink',
      )}
    >
      {children}
      {count !== undefined && <span className={cx('tabular-nums', on ? 'opacity-70' : 'text-ink-3')}>{count}</span>}
    </button>
  )
}

/** A row of chips. On a phone it scrolls sideways, and opens where the last chip is on. */
export function Chips({ label, children, className }: { label: string; children: ReactNode; className?: string }) {
  const row = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    const on = [...(row.current?.querySelectorAll<HTMLElement>('[aria-pressed=true]') ?? [])].at(-1)
    if (on && row.current) row.current.scrollLeft = on.offsetLeft - 20
  }, [])
  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset cannot scroll its content
    <div
      ref={row}
      role="group"
      aria-label={label}
      className={cx(
        'relative flex gap-1.5 max-sm:-mx-5 max-sm:overflow-x-auto max-sm:px-5 max-sm:[scrollbar-width:none] sm:flex-wrap',
        className,
      )}
    >
      {children}
    </div>
  )
}

/** On or off at once. For a choice that is sent together with a form use `Tick`. */
export function Switch({
  on,
  onChange,
  label,
  hint,
  disabled,
  busy,
}: {
  on: boolean
  onChange: (on: boolean) => void
  label: string
  hint?: string
  disabled?: boolean
  busy?: boolean
}) {
  const id = useId()
  return (
    <div className="flex items-start justify-between gap-6">
      <span className="min-w-0">
        <label htmlFor={id} className="font-medium">
          {label}
        </label>
        {hint && <span className="block text-[13px] text-ink-3">{hint}</span>}
      </span>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={on}
        disabled={disabled}
        {...working(busy, () => onChange(!on))}
        className={cx(
          'relative mt-0.5 h-6 w-10.5 shrink-0 rounded-full transition-colors duration-200 disabled:opacity-50 aria-disabled:opacity-50',
          on ? 'bg-ink' : 'bg-line-strong',
        )}
      >
        <span
          className={cx(
            'absolute top-[3px] left-[3px] size-4.5 rounded-full bg-panel shadow-sm transition-transform duration-200',
            on && 'translate-x-4.5',
          )}
        />
      </button>
    </div>
  )
}

export function Tick({ label, className, ...rest }: Omit<ComponentProps<'input'>, 'type'> & { label: ReactNode }) {
  return (
    <label className={cx('flex items-start gap-2.5', className)}>
      <span className="relative mt-px grid size-4.5 shrink-0 place-items-center">
        <input
          type="checkbox"
          className="peer size-full appearance-none rounded-[6px] border border-line-strong bg-panel transition-colors checked:border-ink checked:bg-ink disabled:opacity-50"
          {...rest}
        />
        <Check
          size={13}
          strokeWidth={3}
          aria-hidden="true"
          className="pointer-events-none absolute text-panel opacity-0 peer-checked:opacity-100"
        />
      </span>
      <span>{label}</span>
    </label>
  )
}

/** Title of a part of a page, with the way to all of it. */
export function Heading({ children, to, actions }: { children: ReactNode; to?: string; actions?: ReactNode }) {
  const { t } = useI18n()
  return (
    <div className="mb-4 flex min-h-8 flex-wrap items-center justify-between gap-x-4 gap-y-2">
      <h2 className="text-lg font-semibold">{children}</h2>
      {to && (
        <Link
          to={to}
          viewTransition
          className="group inline-flex items-center gap-1 text-[13px] font-medium text-ink-2 hover:text-ink"
        >
          {t('show_all')}
          <ArrowRight size={14} className="transition-transform group-hover:translate-x-0.5" />
        </Link>
      )}
      {actions}
    </div>
  )
}

/** Names and values with hairlines between them. */
export function Facts({ rows, className }: { rows: [string, ReactNode][]; className?: string }) {
  return (
    <dl className={cx('divide-y divide-line border-y border-line', className)}>
      {rows.map(
        ([k, v]) =>
          !!v && (
            <div key={k} className="grid grid-cols-[minmax(96px,2fr)_3fr] gap-x-5 py-2.5">
              <dt className="text-ink-3">{k}</dt>
              <dd className="min-w-0 break-words">{v}</dd>
            </div>
          ),
      )}
    </dl>
  )
}

/** Holds the place of content that is on its way. */
export function Loading({ className }: { className?: string }) {
  const { t } = useI18n()
  return (
    <div role="status" aria-label={t('loading')} className={cx('flex flex-col gap-3 px-5 py-8 sm:px-8', className)}>
      {[64, 92, 78, 86].map((w) => (
        <span key={w} className="skeleton h-4 rounded-md" style={{ width: `${w}%` }} />
      ))}
    </div>
  )
}

/** Opens a dialog above everything else. */
export function useShown(dialog: RefObject<HTMLDialogElement | null>) {
  // A layout effect ends while the dialog is still in the page: only then the browser hands the focus back.
  useLayoutEffect(() => {
    const d = dialog.current
    d?.showModal()
    return () => d?.close()
  }, [dialog])
}

export function Modal({
  title,
  onClose,
  children,
  footer,
  wide,
  aside,
}: {
  title: string
  onClose: () => void
  children: ReactNode
  footer?: ReactNode
  wide?: boolean
  /** A stage beside the content, such as the drawing of the chosen model. Makes the dialog wide. */
  aside?: ReactNode
}) {
  const ref = useRef<HTMLDialogElement>(null)
  const heading = useId()
  const { t } = useI18n()
  useShown(ref)
  useEffect(() => {
    // Straight to the first field instead of the close button, and among several choices to the chosen one.
    const field = ref.current?.querySelector<HTMLElement>('[data-first], form input, form select, input[type=search]')
    const chosen = field?.matches('[type=radio]') && ref.current?.querySelector<HTMLElement>('[type=radio]:checked')
    ;(chosen || field)?.focus()
  }, [])
  return (
    <dialog
      ref={ref}
      aria-labelledby={heading}
      onCancel={(e) => {
        // Closing a window that chooses files sends the same event through here.
        if (e.target !== e.currentTarget) return
        e.preventDefault()
        onClose()
      }}
      onKeyDown={(e) => e.stopPropagation()}
      className={cx(
        'dialog m-auto max-h-[92dvh] w-[min(94vw,var(--w))] overflow-hidden rounded-[20px] border border-line bg-panel text-ink shadow-pop open:flex',
        aside ? 'max-md:flex-col' : '',
      )}
      style={{ '--w': aside ? '1080px' : wide ? '980px' : '480px' } as React.CSSProperties}
    >
      {aside && (
        <div className="stage relative flex shrink-0 flex-col md:w-[42%]" data-theme="dark">
          {aside}
        </div>
      )}
      <div className="flex min-h-0 min-w-0 flex-1 flex-col">
        <header className="flex items-center justify-between gap-4 pt-4 pr-3 pb-1 pl-6">
          <h2 id={heading} className="min-w-0 text-lg font-semibold break-words">
            {title}
          </h2>
          <IconButton label={t('close')} onClick={onClose}>
            <X size={18} />
          </IconButton>
        </header>
        <div className="min-h-0 flex-1 overflow-y-auto px-6 pt-3 pb-6">{children}</div>
        {footer && (
          <footer className="flex flex-wrap items-center justify-end gap-2 border-t border-line px-6 py-3.5">
            {footer}
          </footer>
        )}
      </div>
    </dialog>
  )
}

export function Confirm({
  title,
  text,
  action,
  busy,
  error,
  onConfirm,
  onClose,
}: {
  title: string
  text: string
  action: string
  busy?: boolean
  error?: string
  onConfirm: () => void
  onClose: () => void
}) {
  const { t } = useI18n()
  return (
    <Modal
      title={title}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button variant="danger" busy={busy} onClick={onConfirm}>
            {action}
          </Button>
        </>
      }
    >
      <p>{text}</p>
      {error && (
        <p className="mt-3 text-fault" role="alert">
          {error}
        </p>
      )}
    </Modal>
  )
}

export function Segmented<T extends string>({
  value,
  options,
  onChange,
  label,
}: {
  value: T
  options: { value: T; label: ReactNode }[]
  onChange: (v: T) => void
  label: string
}) {
  const step = (e: KeyboardEvent<HTMLElement>) => {
    const by = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]
    if (!by) return
    e.preventDefault()
    const to = (options.findIndex((o) => o.value === value) + by + options.length) % options.length
    onChange(options[to]!.value)
    e.currentTarget.querySelectorAll('button')[to]?.focus()
  }
  return (
    <div
      role="radiogroup"
      aria-label={label}
      onKeyDown={step}
      className="inline-flex min-h-9 flex-wrap items-stretch gap-0.5 rounded-[10px] border border-line bg-raised p-0.5"
    >
      {options.map((o) => (
        // biome-ignore lint/a11y/useSemanticElements: a segmented control keeps its own look
        <button
          key={o.value}
          type="button"
          role="radio"
          aria-checked={o.value === value}
          tabIndex={o.value === value ? 0 : -1}
          onClick={() => onChange(o.value)}
          className={cx(
            'inline-flex min-h-7.5 items-center gap-1.5 rounded-lg px-3 text-[13px] font-medium whitespace-nowrap',
            o.value === value ? 'bg-panel text-ink shadow-sm ring-1 ring-line' : 'text-ink-2 hover:text-ink',
          )}
        >
          {o.label}
        </button>
      ))}
    </div>
  )
}

export function Tabs<T extends string>({
  value,
  tabs,
  onChange,
}: {
  value: T
  tabs: { value: T; label: string }[]
  onChange: (v: T) => void
}) {
  const list = useRef<HTMLDivElement>(null)
  const [mark, setMark] = useState<{ left: number; width: number }>()
  const names = tabs.map((x) => x.label).join()
  // The mark follows the chosen tab and its text
  useLayoutEffect(() => {
    const el = list.current
    if (!el) return
    const measure = () => {
      const on = el.querySelector<HTMLElement>('[aria-selected=true]')
      if (on) setMark({ left: on.offsetLeft, width: on.offsetWidth })
    }
    measure()
    // Only the row of tabs moves, never the page.
    const on = el.querySelector<HTMLElement>('[aria-selected=true]')
    if (on && on.offsetLeft < el.scrollLeft) el.scrollLeft = on.offsetLeft
    if (on && on.offsetLeft + on.offsetWidth > el.scrollLeft + el.clientWidth)
      el.scrollLeft = on.offsetLeft + on.offsetWidth - el.clientWidth
    // Not in the key handler: behind a view transition the tab is chosen a moment later.
    if (el.contains(document.activeElement)) on?.focus({ preventScroll: true })
    const watcher = new ResizeObserver(measure)
    watcher.observe(el)
    return () => watcher.disconnect()
  }, [value, names])
  const step = (by: number) => {
    const next = tabs[(tabs.findIndex((x) => x.value === value) + by + tabs.length) % tabs.length]
    if (next) onChange(next.value)
  }
  return (
    <div
      ref={list}
      role="tablist"
      onKeyDown={(e) => {
        if (e.key === 'ArrowRight') step(1)
        if (e.key === 'ArrowLeft') step(-1)
      }}
      className="relative flex gap-1 overflow-x-auto [scrollbar-width:none]"
    >
      {tabs.map((tab) => (
        <button
          key={tab.value}
          type="button"
          role="tab"
          aria-selected={tab.value === value}
          tabIndex={tab.value === value ? 0 : -1}
          onClick={() => onChange(tab.value)}
          className={cx(
            'px-3.5 py-3 font-medium whitespace-nowrap transition-colors focus-visible:-outline-offset-4',
            tab.value === value ? 'text-ink' : 'text-ink-2 hover:text-ink',
          )}
        >
          {tab.label}
        </button>
      ))}
      {mark && (
        <span
          aria-hidden="true"
          className="absolute bottom-0 left-0 h-[3px] rounded-t-full bg-ink transition-[transform,width] duration-300 ease-[cubic-bezier(0.2,0.8,0.2,1)]"
          style={{ width: mark.width - 16, transform: `translateX(${mark.left + 8}px)` }}
        />
      )}
    </div>
  )
}

export function Panel({
  title,
  actions,
  children,
  className,
}: {
  title?: ReactNode
  actions?: ReactNode
  children: ReactNode
  className?: string
}) {
  return (
    <section className={cx('rounded-2xl border border-line bg-panel shadow-panel', className)}>
      {title && (
        <header className="flex min-h-12 flex-wrap items-center justify-between gap-3 border-b border-line px-4 py-2">
          <h2 className="min-w-40 flex-1 font-semibold">{title}</h2>
          {actions}
        </header>
      )}
      {children}
    </section>
  )
}

export function Empty({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="mx-auto flex max-w-md flex-col items-center gap-3 px-6 py-16 text-center">
      <p className="text-lg font-semibold text-balance">{title}</p>
      {children}
    </div>
  )
}

/** For a button that disappears with its own work: the keyboard stays on the page. */
export const focusPage = (from: Element) => from.closest('main')?.focus()

/** Errors whose own sentence says what to do. For the others the words of the driver matter. */
const CLEAR = new Set(['timeout', 'unreachable', 'auth', 'blocked'])

/** What a driver found out about an error. Drivers write English only. */
export function DriverSays({ kind, words }: { kind: string | null | undefined; words: string | null | undefined }) {
  const said = words?.replace(/^[^:]+: /, '')
  if (!kind || !said || CLEAR.has(kind)) return null
  return (
    <span lang="en" className="mt-0.5 block text-[13px] text-ink-2 [overflow-wrap:anywhere]">
      {said}
    </span>
  )
}

/** What went wrong. Something that could not be read gets a way to ask for it again. */
export function ErrorNote({ error, onRetry }: { error: unknown; onRetry?: () => void }) {
  const i18n = useI18n()
  if (!error) return null
  return (
    <div
      role="alert"
      className="flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-[10px] bg-fault-soft py-2 pr-2 pl-3 text-[13px] text-fault"
    >
      <p className="min-w-0 [overflow-wrap:anywhere]">
        {i18n.error(error)}
        {error instanceof ApiError && error.code.startsWith('device_') && (
          <DriverSays kind={error.code.slice(7)} words={error.detail} />
        )}
        {error instanceof ApiError && error.code === 'data_not_ready' && (
          <DriverSays kind="precondition" words={error.detail} />
        )}
      </p>
      {onRetry && (
        <Button
          small
          onClick={(e) => {
            focusPage(e.currentTarget)
            onRetry()
          }}
        >
          <RotateCw size={14} />
          {i18n.t('retry')}
        </Button>
      )}
    </div>
  )
}

/** Browsers give the clipboard to https and localhost only, and plants often use plain http. */
export async function copyText(text: string, from: HTMLElement) {
  if (navigator.clipboard) return navigator.clipboard.writeText(text)
  const field = document.createElement('textarea')
  field.value = text
  // Beside the button, because outside an open dialog nothing can be selected.
  from.after(field)
  field.select()
  document.execCommand('copy')
  field.remove()
  from.focus()
}

export function CopyButton({ text }: { text: string }) {
  const { t } = useI18n()
  const [done, setDone] = useState(false)
  return (
    <Button
      small
      aria-live="polite"
      onClick={async (e) => {
        await copyText(text, e.currentTarget)
        setDone(true)
        setTimeout(() => setDone(false), 1600)
      }}
    >
      {done ? t('copied') : t('copy')}
    </Button>
  )
}

/** A small menu below its trigger. It closes when one of its entries was used or the focus goes elsewhere. */
export function Menu({
  trigger,
  children,
  start,
  up,
}: {
  trigger: (open: boolean, toggle: () => void) => ReactNode
  children: ReactNode
  /** Lines up with the left edge of its trigger, for menus at the left of a page. */
  start?: boolean
  /** Opens above its trigger, for bars at the bottom of a page. */
  up?: boolean
}) {
  const [open, setOpen] = useState(false)
  const ref = useRef<HTMLDivElement>(null)
  const close = () => {
    // The focus goes back to the trigger instead of disappearing with the entry.
    if (ref.current?.contains(document.activeElement)) ref.current.querySelector('button')?.focus()
    setOpen(false)
  }
  useEffect(() => {
    if (!open) return
    const outside = (e: PointerEvent) => !ref.current?.contains(e.target as Node) && setOpen(false)
    const onKey = (e: globalThis.KeyboardEvent) => e.key === 'Escape' && close()
    addEventListener('pointerdown', outside)
    addEventListener('keydown', onKey)
    return () => {
      removeEventListener('pointerdown', outside)
      removeEventListener('keydown', onKey)
    }
  }, [open])
  const move = (e: KeyboardEvent<HTMLElement>) => {
    const by = { ArrowDown: 1, ArrowUp: -1 }[e.key]
    if (!open || !by || (e.target as Element).closest('input, select')) return
    e.preventDefault()
    // The first button is the trigger.
    const [, ...list] = e.currentTarget.querySelectorAll<HTMLElement>('button:not(:disabled)')
    const from = list.indexOf(document.activeElement as HTMLElement)
    list[from < 0 && by < 0 ? list.length - 1 : (from + by + list.length) % list.length]?.focus()
  }
  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: the arrow keys only move between the buttons inside
    <div
      ref={ref}
      className="relative"
      onKeyDown={move}
      onBlur={(e) => e.relatedTarget && !e.currentTarget.contains(e.relatedTarget) && setOpen(false)}
    >
      {trigger(open, () => setOpen(!open))}
      {open && (
        // biome-ignore lint/a11y/noStaticElementInteractions: only closes the menu after one of its buttons was used
        // biome-ignore lint/a11y/useKeyWithClickEvents: the buttons inside handle the keyboard
        <div
          onClick={close}
          className={cx(
            'absolute z-30 flex min-w-48 flex-col rounded-xl border border-line bg-panel p-1 shadow-pop',
            up ? 'bottom-full mb-2' : 'mt-1',
            start ? 'left-0' : 'right-0',
          )}
        >
          {children}
        </div>
      )}
    </div>
  )
}

export function MenuItem({
  danger,
  className,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { danger?: boolean }) {
  return (
    <button
      type="button"
      className={cx(
        'flex items-center gap-2 rounded-lg px-2.5 py-1.5 text-left hover:bg-raised disabled:opacity-40',
        danger ? 'text-fault' : 'text-ink',
        className,
      )}
      {...rest}
    />
  )
}
