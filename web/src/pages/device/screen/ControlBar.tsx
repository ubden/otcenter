import type RFB from '@novnc/novnc'
import {
  Camera,
  ChevronUp,
  Frame,
  Hand,
  Image as ImageIcon,
  Keyboard,
  type LucideIcon,
  Maximize,
  Minimize,
  Monitor,
  X,
} from 'lucide-react'
import { type ButtonHTMLAttributes, type RefObject, useEffect, useRef, useState } from 'react'
import { useI18n } from '../../../i18n'
import { cx, Menu } from '../../../ui/base'
import { clock, useSeconds } from '../../../ui/clock'

/** The bar folds away after this long without anybody using it. */
const REST = 5000

/** Keys a browser keeps for itself, or that a tablet does not have. */
const KEYS: [string, number, string][] = [
  ['Esc', 0xff1b, 'Escape'],
  ['Tab', 0xff09, 'Tab'],
  ...Array.from({ length: 12 }, (_, i): [string, number, string] => [`F${i + 1}`, 0xffbe + i, `F${i + 1}`]),
]

const QUALITY = [
  ['screen_quality_sharp', 9],
  ['screen_quality_even', 6],
  ['screen_quality_light', 1],
] as const

/**
 * What can be done with a running session. It folds into a small sign that always says
 * whether somebody watches or controls, and comes back by pointer, touch or keyboard.
 */
export function ControlBar({
  rfb,
  traffic,
  since,
  recorded,
  control,
  mayControl,
  computer,
  others,
  bare,
  framed,
  onBare,
  onControl,
  onSave,
  onEnd,
}: {
  rfb: RefObject<RFB | undefined>
  traffic: RefObject<number>
  since: number
  recorded: boolean
  control: boolean
  mayControl: boolean
  /** An industrial PC, which knows Ctrl+Alt+Del. */
  computer: boolean
  /** Names of the others who are at the panel now. */
  others: string[]
  bare: boolean
  /** The drawing has a display into which the picture can go. */
  framed: boolean
  onBare: (bare: boolean) => void
  onControl: (on: boolean) => void
  onSave: () => void
  onEnd: () => void
}) {
  const { t } = useI18n()
  const bar = useRef<HTMLDivElement>(null)
  const sign = useRef<HTMLButtonElement>(null)
  const [open, setOpen] = useFolding(bar, sign, control)
  const [quality, setQuality] = useState<number>(6)
  const [full, toggleFull] = useFullScreen()
  // Giving control back ends the old connection, and its bar went with it. The keyboard goes on here.
  useEffect(() => {
    if (document.activeElement === document.body) sign.current?.focus()
  }, [])
  // A new connection knows nothing of what was chosen before.
  useEffect(() => {
    if (rfb.current) rfb.current.qualityLevel = quality
  }, [rfb, quality, since])

  return (
    <div
      ref={bar}
      role="toolbar"
      aria-label={t('screen_bar')}
      data-open={open}
      onPointerEnter={(e) => e.pointerType === 'mouse' && setOpen(true)}
      // Back to the panel, unless a menu of the bar takes this key.
      onKeyDown={(e) => e.key === 'Escape' && !openMenu(bar.current) && rfb.current?.focus()}
      className="screen-bar rounded-[22px] bg-panel/92 text-[13px] font-medium shadow-pop ring-1 ring-ink/12 backdrop-blur-md"
    >
      <button
        ref={sign}
        type="button"
        aria-expanded={open}
        aria-label={`${t(control ? 'screen_you_control' : 'screen_you_watch')}. ${t(open ? 'screen_bar_fold' : 'screen_bar_open')}`}
        onClick={() => setOpen(!open)}
        className="flex h-11 shrink-0 items-center gap-2.5 rounded-[22px] pr-3 pl-4 whitespace-nowrap max-sm:justify-center"
      >
        {control ? <Hand size={16} className="text-warn" /> : <Monitor size={16} />}
        <span className={cx(control && 'text-warn')}>{t(control ? 'screen_you_control' : 'screen_you_watch')}</span>
        <Clock since={since} />
        {recorded && (
          <span className="flex items-center gap-1.5 text-ink-2">
            <span className="size-2 rounded-full bg-fault" />
            {t('screen_recorded')}
          </span>
        )}
        {others.length > 0 && (
          <span className="text-ink-2" title={others.join(', ')}>
            {t('screen_others', { names: others.length > 2 ? others.length : others.join(', ') })}
          </span>
        )}
        <ChevronUp
          size={15}
          aria-hidden="true"
          className={cx('text-ink-3 transition-transform duration-300', open && 'rotate-180 sm:-rotate-90')}
        />
      </button>
      <div className="screen-tools" inert={!open}>
        <div className="flex min-w-0 items-center gap-0.5 pr-2 max-sm:grid max-sm:grid-cols-2 max-sm:gap-1 max-sm:p-2">
          {mayControl &&
            (control ? (
              <Tool icon={Hand} label={t('screen_release')} onClick={() => onControl(false)} />
            ) : (
              <Tool icon={Hand} label={t('screen_take')} strong onClick={() => onControl(true)} />
            ))}
          {framed && (
            <Tool
              icon={Frame}
              label={t(bare ? 'screen_with_panel' : 'screen_only_picture')}
              onClick={() => onBare(!bare)}
            />
          )}
          <Menu
            up
            trigger={(shown, toggle) => (
              <Tool icon={ImageIcon} label={t('screen_quality')} aria-expanded={shown} onClick={toggle} />
            )}
          >
            <div role="radiogroup" aria-label={t('screen_quality')} className="w-60">
              {QUALITY.map(([key, level]) => (
                // biome-ignore lint/a11y/useSemanticElements: a choice in a menu keeps the look of the menu
                <button
                  key={key}
                  type="button"
                  role="radio"
                  aria-checked={quality === level}
                  onClick={() => setQuality(level)}
                  className={cx(
                    'flex w-full items-center justify-between rounded-lg px-2.5 py-2 text-left hover:bg-raised',
                    quality === level ? 'text-ink' : 'font-normal text-ink-2',
                  )}
                >
                  {t(key)}
                  {quality === level && <span className="size-1.5 rounded-full bg-ink" />}
                </button>
              ))}
              <Traffic traffic={traffic} />
            </div>
          </Menu>
          {control && (
            <Menu
              up
              trigger={(shown, toggle) => (
                <Tool icon={Keyboard} label={t('screen_keys')} aria-expanded={shown} onClick={toggle} />
              )}
            >
              {/* Several keys may follow each other, so pressing one leaves the menu open. */}
              {/* biome-ignore lint/a11y/noStaticElementInteractions: only keeps the menu open */}
              {/* biome-ignore lint/a11y/useKeyWithClickEvents: the buttons inside handle the keyboard */}
              <div className="w-64 p-1" onClick={(e) => e.stopPropagation()}>
                <div className="grid grid-cols-4 gap-1">
                  {KEYS.map(([label, keysym, code]) => (
                    <Key key={label} onClick={() => rfb.current?.sendKey(keysym, code)}>
                      {label}
                    </Key>
                  ))}
                  {computer && (
                    <Key className="col-span-2" onClick={() => rfb.current?.sendCtrlAltDel()}>
                      Ctrl+Alt+Del
                    </Key>
                  )}
                </div>
                <p className="mt-2 px-1 text-xs font-normal text-ink-3">{t('screen_keys_p')}</p>
              </div>
            </Menu>
          )}
          <Tool icon={Camera} label={t('screen_save')} onClick={onSave} />
          <Tool
            icon={full ? Minimize : Maximize}
            label={t(full ? 'screen_full_off' : 'screen_full')}
            onClick={toggleFull}
          />
          <Tool icon={X} label={t('screen_finish')} onClick={onEnd} />
        </div>
      </div>
    </div>
  )
}

function Tool({
  icon: Icon,
  label,
  strong,
  ...rest
}: ButtonHTMLAttributes<HTMLButtonElement> & { icon: LucideIcon; label: string; strong?: boolean }) {
  return (
    <button
      type="button"
      title={label}
      className={cx(
        'flex h-9 w-full items-center gap-2 rounded-full px-3 whitespace-nowrap transition-colors',
        strong ? 'bg-ink text-panel hover:bg-ink/88' : 'text-ink-2 hover:bg-ink/10 hover:text-ink',
      )}
      {...rest}
    >
      <Icon size={16} className="shrink-0" />
      <span className={cx(!strong && 'sm:max-xl:sr-only')}>{label}</span>
    </button>
  )
}

function Key({ className, ...rest }: ButtonHTMLAttributes<HTMLButtonElement>) {
  return (
    <button
      type="button"
      className={cx('h-9 rounded-lg bg-ink/8 font-mono text-xs transition-colors hover:bg-ink/18', className)}
      {...rest}
    />
  )
}

function Clock({ since }: { since: number }) {
  const [now, setNow] = useState(Date.now)
  useSeconds(() => setNow(Date.now()))
  return <span className="font-normal text-ink-2 tabular-nums">{clock(now - since)}</span>
}

/** How much the picture takes from the network right now. */
function Traffic({ traffic }: { traffic: RefObject<number> }) {
  const { t, locale } = useI18n()
  const [rate, setRate] = useState<number>()
  const before = useRef(traffic.current)
  useSeconds(() => {
    setRate(traffic.current - before.current)
    before.current = traffic.current
  })
  const kb = rate === undefined ? '–' : new Intl.NumberFormat(locale, { maximumFractionDigits: 0 }).format(rate / 1024)
  return (
    <p className="mt-1 border-t border-line px-2.5 pt-2 pb-1 text-xs font-normal text-ink-3 tabular-nums">
      {t('screen_traffic', { n: kb })}
      <span className="mt-0.5 block">{t('screen_quality_p')}</span>
    </p>
  )
}

function useFullScreen(): [boolean, () => void] {
  const [full, setFull] = useState(!!document.fullscreenElement)
  useEffect(() => {
    const change = () => setFull(!!document.fullscreenElement)
    document.addEventListener('fullscreenchange', change)
    return () => {
      document.removeEventListener('fullscreenchange', change)
      // The rest of the program has no way out of it.
      if (document.fullscreenElement) document.exitFullscreen().catch(() => {})
    }
  }, [])
  return [
    full,
    () =>
      full
        ? void document.exitFullscreen().catch(() => {})
        : void document.documentElement.requestFullscreen().catch(() => {}),
  ]
}

const openMenu = (bar: HTMLElement | null) => bar?.querySelector('.screen-tools [aria-expanded=true]')

/** Open at first, then folded until it is wanted. */
function useFolding(bar: RefObject<HTMLElement | null>, sign: RefObject<HTMLElement | null>, control: boolean) {
  const [open, setOpen] = useState(true)
  // Taking and leaving control changes what the bar offers, so it shows itself.
  useEffect(() => setOpen(true), [control])

  useEffect(() => {
    const el = bar.current
    if (!open || !el) return
    let timer = 0
    const wait = () => {
      clearTimeout(timer)
      timer = window.setTimeout(fold, REST)
    }
    const fold = () => {
      if (openMenu(el) || el.matches(':hover')) return wait()
      if (el.contains(document.activeElement)) sign.current?.focus()
      setOpen(false)
    }
    wait()
    el.addEventListener('pointermove', wait)
    el.addEventListener('keydown', wait)
    return () => {
      clearTimeout(timer)
      el.removeEventListener('pointermove', wait)
      el.removeEventListener('keydown', wait)
    }
  }, [open, bar, sign])

  // The panel gets every key while it is controlled, Tab included. This is the way out, and
  // the same one as in a remote desktop.
  useEffect(() => {
    let leaving = false
    const down = (e: KeyboardEvent) => {
      if (!(e.ctrlKey && e.altKey && e.key === 'Home')) return
      e.preventDefault()
      e.stopPropagation()
      leaving = true
      setOpen(true)
    }
    // Only when Ctrl and Alt are up again: otherwise the panel would think they are still held.
    const up = (e: KeyboardEvent) => {
      if (!leaving || e.ctrlKey || e.altKey) return
      leaving = false
      setTimeout(() => sign.current?.focus())
    }
    addEventListener('keydown', down, true)
    addEventListener('keyup', up, true)
    return () => {
      removeEventListener('keydown', down, true)
      removeEventListener('keyup', up, true)
    }
  }, [sign])
  return [open, setOpen] as const
}
