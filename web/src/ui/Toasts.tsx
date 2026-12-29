import { X } from 'lucide-react'
import { useCallback } from 'react'
import { Link } from 'react-router'
import { create } from 'zustand'
import { useEventFeed } from '../api/live'
import { useDevices } from '../api/queries'
import type { Event } from '../api/types'
import { useI18n } from '../i18n'
import { IconButton } from './base'
import { Mark, type Shown } from './device'

interface Toast {
  id: number
  text: string
  title?: string
  to?: string
  mark?: Shown
}

let counter = 0
export const useToasts = create<{
  list: Toast[]
  show: (t: Omit<Toast, 'id'>, ms?: number) => void
  hide: (id: number) => void
}>((set, get) => ({
  list: [],
  show: (t, ms = 5000) => {
    const id = ++counter
    set({ list: [...get().list, { ...t, id }].slice(-4) })
    setTimeout(() => get().hide(id), ms)
  },
  hide: (id) => set({ list: get().list.filter((t) => t.id !== id) }),
}))

const MARKS: Record<string, Shown> = {
  'device.offline': 'offline',
  'device.online': 'ok',
  'device.fault': 'fault',
  'device.recovered': 'ok',
}

/** Announces what just happened in the plant, and confirms the user's own actions. */
export function Toasts() {
  const { list, show, hide } = useToasts()
  const { event, t } = useI18n()
  const devices = useDevices().data
  const announce = useCallback(
    (e: Event) => {
      if (e.severity === 'info' && !MARKS[e.kind]) return
      const d = devices?.find((x) => x.id === e.device_id)
      show(
        { title: d?.name, text: event(e), to: d ? `/cihaz/${d.id}` : undefined, mark: MARKS[e.kind] ?? 'warning' },
        8000,
      )
    },
    [devices, event, show],
  )
  useEventFeed(announce)
  return (
    <div aria-live="polite" className="fixed right-4 bottom-4 z-50 flex w-80 max-w-[calc(100vw-2rem)] flex-col gap-2">
      {list.map((x) => (
        <div
          key={x.id}
          className="toast-in flex items-start gap-2.5 rounded-lg border border-line bg-panel py-2 pr-1.5 pl-3 shadow-lg"
        >
          {x.mark && <Mark c={x.mark} size={16} className="mt-1" />}
          <div className="min-w-0 flex-1 py-0.5">
            {x.title &&
              (x.to ? (
                <Link to={x.to} className="font-semibold hover:underline">
                  {x.title}
                </Link>
              ) : (
                <p className="font-semibold">{x.title}</p>
              ))}
            <p className="text-[13px] text-ink-2">{x.text}</p>
          </div>
          <IconButton label={t('close')} className="size-7" onClick={() => hide(x.id)}>
            <X size={15} />
          </IconButton>
        </div>
      ))}
    </div>
  )
}
