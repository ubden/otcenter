import { X } from 'lucide-react'
import {
  type ButtonHTMLAttributes,
  createContext,
  type InputHTMLAttributes,
  type ReactNode,
  type SelectHTMLAttributes,
  useContext,
  useEffect,
  useId,
  useRef,
  useState,
} from 'react'
import { useI18n } from '../i18n'

export const cx = (...parts: (string | false | null | undefined)[]) => parts.filter(Boolean).join(' ')

const VARIANTS = {
  primary: 'bg-ink text-panel hover:bg-ink/88',
  plain: 'bg-panel text-ink border border-line shadow-panel hover:border-line-strong',
  quiet: 'text-ink-2 hover:bg-raised hover:text-ink',
  danger: 'bg-fault text-white hover:brightness-110 dark:text-[#2a0b09]',
}

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: keyof typeof VARIANTS
  small?: boolean
  busy?: boolean
}

export function Button({ variant = 'plain', small, busy, className, children, disabled, ...rest }: ButtonProps) {
  return (
    <button
      type="button"
      disabled={disabled || busy}
      aria-busy={busy || undefined}
      className={cx(
        'inline-flex shrink-0 items-center justify-center gap-1.5 rounded-[10px] font-medium whitespace-nowrap transition-[color,background-color,border-color,transform] active:scale-[0.98] disabled:cursor-not-allowed disabled:opacity-50',
        small ? 'h-7 px-2 text-[13px]' : 'h-9 px-3.5',
        VARIANTS[variant],
        className,
      )}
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

const FieldId = createContext<string | undefined>(undefined)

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
  return (
    <div className={cx('flex min-w-0 flex-col gap-1', className)}>
      <label htmlFor={id} className="text-[13px] font-medium text-ink-2">
        {label}
      </label>
      <FieldId value={id}>{children}</FieldId>
      {error ? (
        <p className="text-[13px] text-fault" role="alert">
          {error}
        </p>
      ) : (
        hint && <p className="text-[13px] text-ink-3">{hint}</p>
      )}
    </div>
  )
}

const CONTROL =
  'h-9 min-w-0 rounded-[10px] border border-line-strong bg-panel px-2.5 text-ink placeholder:text-ink-3 focus-visible:outline-offset-0 disabled:opacity-60'

/** Fields fill their row unless the caller gives them a width. */
const width = (className = '') => (/(^|\s)w-/.test(className) ? '' : 'w-full')

export function Input({ className, ...rest }: InputHTMLAttributes<HTMLInputElement>) {
  return <input id={useContext(FieldId)} className={cx(CONTROL, width(className), className)} {...rest} />
}

export function Select({ className, ...rest }: SelectHTMLAttributes<HTMLSelectElement>) {
  return <select id={useContext(FieldId)} className={cx(CONTROL, width(className), 'pr-7', className)} {...rest} />
}

export function Modal({
  title,
  onClose,
  children,
  footer,
  wide,
}: {
  title: string
  onClose: () => void
  children: ReactNode
  footer?: ReactNode
  wide?: boolean
}) {
  const ref = useRef<HTMLDialogElement>(null)
  const { t } = useI18n()
  useEffect(() => {
    const d = ref.current
    if (!d || d.open) return
    d.showModal()
    // Straight to the first field instead of the close button.
    d.querySelector<HTMLElement>('form input, form select, input[type=search]')?.focus()
  }, [])
  return (
    <dialog
      ref={ref}
      onCancel={(e) => {
        e.preventDefault()
        onClose()
      }}
      onKeyDown={(e) => e.stopPropagation()}
      className={cx(
        'm-auto max-h-[92dvh] w-[min(94vw,var(--w))] flex-col rounded-2xl border border-line bg-panel text-ink shadow-pop open:flex',
      )}
      style={{ '--w': wide ? '980px' : '460px' } as React.CSSProperties}
    >
      <header className="flex items-center justify-between gap-4 border-b border-line py-2.5 pr-2.5 pl-5">
        <h2 className="text-base font-semibold">{title}</h2>
        <IconButton label={t('close')} onClick={onClose}>
          <X size={18} />
        </IconButton>
      </header>
      <div className="min-h-0 flex-1 overflow-y-auto p-5">{children}</div>
      {footer && (
        <footer className="flex flex-wrap items-center justify-end gap-2 border-t border-line px-5 py-3">
          {footer}
        </footer>
      )}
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
  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="inline-flex h-9 items-center gap-0.5 rounded-[10px] border border-line bg-raised p-0.5"
    >
      {options.map((o) => (
        // biome-ignore lint/a11y/useSemanticElements: a segmented control keeps its own look
        <button
          key={o.value}
          type="button"
          role="radio"
          aria-checked={o.value === value}
          onClick={() => onChange(o.value)}
          className={cx(
            'inline-flex h-full items-center gap-1.5 rounded-lg px-3 text-[13px] font-medium',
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
  return (
    <div role="tablist" className="flex flex-wrap gap-1 border-b border-line">
      {tabs.map((tab) => (
        <button
          key={tab.value}
          type="button"
          role="tab"
          aria-selected={tab.value === value}
          onClick={() => onChange(tab.value)}
          className={cx(
            '-mb-px border-b-2 px-3 py-2.5 font-medium whitespace-nowrap transition-colors',
            tab.value === value ? 'border-ink text-ink' : 'border-transparent text-ink-2 hover:text-ink',
          )}
        >
          {tab.label}
        </button>
      ))}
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
    <div className="mx-auto flex max-w-md flex-col items-center gap-3 px-6 py-12 text-center">
      <p className="font-semibold">{title}</p>
      {children}
    </div>
  )
}

export function ErrorNote({ error }: { error: unknown }) {
  const i18n = useI18n()
  if (!error) return null
  return (
    <p role="alert" className="rounded-md bg-fault-soft px-3 py-2 text-[13px] text-fault">
      {i18n.error(error)}
    </p>
  )
}

export function CopyButton({ text }: { text: string }) {
  const { t } = useI18n()
  const [done, setDone] = useState(false)
  return (
    <Button
      small
      onClick={async () => {
        await navigator.clipboard.writeText(text)
        setDone(true)
        setTimeout(() => setDone(false), 1600)
      }}
    >
      {done ? t('copied') : t('copy')}
    </Button>
  )
}

/** A small menu that closes on any click outside. */
export function Menu({
  trigger,
  children,
}: {
  trigger: (open: boolean, toggle: () => void) => ReactNode
  children: ReactNode
}) {
  const [open, setOpen] = useState(false)
  const ref = useRef<HTMLDivElement>(null)
  useEffect(() => {
    if (!open) return
    const outside = (e: PointerEvent) => !ref.current?.contains(e.target as Node) && setOpen(false)
    const onKey = (e: KeyboardEvent) => e.key === 'Escape' && setOpen(false)
    addEventListener('pointerdown', outside)
    addEventListener('keydown', onKey)
    return () => {
      removeEventListener('pointerdown', outside)
      removeEventListener('keydown', onKey)
    }
  }, [open])
  return (
    <div ref={ref} className="relative">
      {trigger(open, () => setOpen(!open))}
      {open && (
        // biome-ignore lint/a11y/noStaticElementInteractions: only closes the menu after one of its buttons was used
        // biome-ignore lint/a11y/useKeyWithClickEvents: the buttons inside handle the keyboard
        <div
          onClick={() => setOpen(false)}
          className="absolute right-0 z-30 mt-1 flex min-w-48 flex-col rounded-xl border border-line bg-panel p-1 shadow-pop"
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
