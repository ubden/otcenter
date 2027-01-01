import { ArrowRight, X } from 'lucide-react'
import { type FocusEvent, useCallback, useEffect, useRef, useState } from 'react'
import { Link } from 'react-router'
import { create } from 'zustand'
import { useEventFeed } from '../api/live'
import { useDevices, useLibrary, useStatus } from '../api/queries'
import type { Event } from '../api/types'
import { useI18n } from '../i18n'
import { cx, IconButton } from './base'
import { DeviceArt, Mark, type Shown } from './device'
import { covers, topics } from './topics'

interface Toast {
  id: number
  at: number
  /** How long it stays while nobody looks at it closer. */
  ms: number
  text: string
  title?: string
  /** Where its action leads; the page of a device brings its drawing along. */
  to?: string
  mark?: Shown
  /** What it is about. It goes as soon as something newer tells about all of that. */
  about?: string[]
}

/** More at once would be a list, and that is what the page of events is for. A phone has room for one. */
const room = () => (matchMedia('(max-width: 767px)').matches ? 1 : 3)
const KEPT = 40

let counter = 0
export const useToasts = create<{
  list: Toast[]
  /** On a page; as one slim line above the picture of a panel; or waiting until somebody can look. */
  place: 'page' | 'strip' | 'later'
  show: (t: Omit<Toast, 'id' | 'at' | 'ms'>, ms?: number) => void
  hide: (id: number) => void
}>((set, get) => ({
  list: [],
  place: 'page',
  show: (t, ms = 5000) => {
    const older = get().list.filter((x) => !covers(t.about, x.about))
    set({ list: [...older, { ...t, ms, at: Date.now(), id: ++counter }].slice(-KEPT) })
  },
  hide: (id) => set({ list: get().list.filter((t) => t.id !== id) }),
}))

const MARKS: Record<string, Shown> = {
  'device.offline': 'offline',
  'device.online': 'ok',
  'way.lost': 'offline',
  'way.back': 'ok',
  'device.fault': 'fault',
  'device.recovered': 'ok',
  'device.warning': 'warning',
  'device.cleared': 'ok',
  'program.restored': 'ok',
  'load.done': 'ok',
  'copy.back': 'ok',
}

/** Announces what just happened in the plant, and confirms the user's own actions. */
export function Toasts() {
  const { list, place, show, hide } = useToasts()
  const { event, t } = useI18n()
  const devices = useDevices().data
  const away = useAway()
  const [held, setHeld] = useState(false)
  const box = useRef<HTMLElement>(null)
  const announce = useCallback(
    (e: Event) => {
      const state = MARKS[e.kind]
      if (e.severity === 'info' && !state) return
      const d = devices?.find((x) => x.id === e.device_id)
      const program = /^(program|backup|load)\./.test(e.kind)
      show(
        {
          title: d?.name,
          text: event(e),
          to: d ? `/cihaz/${d.id}${program ? '?sekme=history' : ''}` : undefined,
          mark: state ?? 'warning',
          about: topics(e),
        },
        8000,
      )
    },
    [devices, event, show],
  )
  useEventFeed(announce)

  // Nothing disappears unread: not under the pointer, not at the keyboard, not in a hidden window.
  const resting = held || away || place === 'later'
  const seen = { page: room(), strip: 1, later: 0 }[place]
  const more = list.length - seen
  // What had the focus or the pointer is gone with the message, and says no goodbye.
  const close = (id: number) => {
    hide(id)
    setHeld(list.length > 1 && !!box.current?.matches(':hover'))
  }
  return (
    <section
      ref={box}
      data-place={place}
      aria-label={t('toasts')}
      aria-live="polite"
      onPointerEnter={() => setHeld(true)}
      onPointerLeave={() => setHeld(false)}
      onFocus={() => setHeld(true)}
      onBlur={(e: FocusEvent) => setHeld(e.currentTarget.contains(e.relatedTarget))}
      className="toasts z-50 flex flex-col gap-2"
    >
      {list.map((x) => (
        <Life key={x.id} ms={x.ms} resting={resting} onEnd={() => hide(x.id)} />
      ))}
      {more > 0 && place === 'page' && (
        <Link
          to="/olaylar"
          className="toast-in self-end rounded-full bg-ink px-3.5 py-1.5 text-[13px] font-medium text-panel shadow-pop"
        >
          {t('toasts_more', { n: more })}
        </Link>
      )}
      {list.slice(list.length - Math.min(seen, list.length)).map((x) => (
        <Item key={x.id} toast={x} slim={place === 'strip'} onClose={() => close(x.id)} />
      ))}
    </section>
  )
}

/** Whether the window is hidden behind others. */
function useAway() {
  const [away, setAway] = useState(document.hidden)
  useEffect(() => {
    const look = () => setAway(document.hidden)
    document.addEventListener('visibilitychange', look)
    return () => document.removeEventListener('visibilitychange', look)
  }, [])
  return away
}

/** The time a message has left. It stands still while `resting`. */
function Life({ ms, resting, onEnd }: { ms: number; resting: boolean; onEnd: () => void }) {
  const left = useRef(ms)
  const end = useRef(onEnd)
  end.current = onEnd
  useEffect(() => {
    if (resting) return
    const from = Date.now()
    const timer = setTimeout(() => end.current(), left.current)
    return () => {
      clearTimeout(timer)
      left.current = Math.max(1500, left.current - (Date.now() - from))
    }
  }, [resting])
  return null
}

function Item({ toast: x, slim, onClose }: { toast: Toast; slim: boolean; onClose: () => void }) {
  const { t, ago } = useI18n()
  const lib = useLibrary()
  const id = x.to?.match(/^\/cihaz\/([^/?]+)/)?.[1]
  const status = useStatus(id)
  const device = useDevices().data?.find((d) => d.id === id)
  const model = lib.byId.get(device?.model_id ?? '')?.model
  const old = Date.now() - x.at > 60_000
  const action = x.to && (
    <Link
      to={x.to}
      onClick={onClose}
      className="inline-flex min-h-6 shrink-0 items-center gap-1 font-medium text-accent hover:underline"
    >
      <span className={slim ? 'max-sm:sr-only' : undefined}>
        {t(x.to.includes('sekme=history') ? 'toast_program' : 'look_open')}
      </span>
      <ArrowRight size={13} />
    </Link>
  )
  if (slim)
    return (
      <article className="toast-in flex h-12 items-center gap-2.5 rounded-2xl border border-line bg-panel pr-1.5 pl-3.5 text-[13px] shadow-pop">
        {x.mark && <Mark c={x.mark} size={14} />}
        <div className="min-w-0 flex-1 leading-tight">
          {x.title && <p className="truncate font-semibold">{x.title}</p>}
          <p className={cx('truncate', x.title && 'text-ink-2')}>{x.text}</p>
        </div>
        {action}
        <IconButton label={t('close')} onClick={onClose}>
          <X size={15} />
        </IconButton>
      </article>
    )
  return (
    <article className="toast-in flex items-center gap-3.5 rounded-2xl border border-line bg-panel p-2 pl-3 shadow-pop">
      {model ? (
        <span className="grid h-14 w-15 shrink-0 place-items-center">
          <DeviceArt model={model} status={status ?? null} fit={{ w: 60, h: 56 }} />
        </span>
      ) : (
        x.mark && <Mark c={x.mark} size={18} className="ml-1" />
      )}
      <div className="min-w-0 flex-1 py-1">
        {x.title && (
          <p className="flex items-center gap-1.5 font-semibold">
            {model && x.mark && <Mark c={x.mark} size={13} />}
            <span className="truncate">{x.title}</span>
          </p>
        )}
        <p className={cx('text-[13px]', x.title ? 'line-clamp-3 text-ink-2' : 'font-medium')}>{x.text}</p>
        {(x.to || old) && (
          <p className="mt-0.5 flex items-center gap-3 text-[13px]">
            {action}
            {old && <span className="text-ink-3">{ago(x.at)}</span>}
          </p>
        )}
      </div>
      <IconButton label={t('close')} className="self-start" onClick={onClose}>
        <X size={15} />
      </IconButton>
    </article>
  )
}
