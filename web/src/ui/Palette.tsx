import { Search } from 'lucide-react'
import { useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate } from 'react-router'
import { useAreas, useDevices, useLibrary, useStatuses } from '../api/queries'
import type { Device, Model } from '../api/types'
import { useI18n } from '../i18n'
import { matches } from '../text'
import { cx } from './base'
import { DeviceArt, Mark, shown } from './device'

interface Row {
  key: string
  to: string
  title: string
  sub: string
  model?: Model
  device?: Device
}

export function Palette({ onClose }: { onClose: () => void }) {
  const { t } = useI18n()
  const go = useNavigate()
  const [q, setQ] = useState('')
  const [at, setAt] = useState(0)
  const devices = useDevices().data
  const areas = useAreas().data
  const lib = useLibrary()
  const statuses = useStatuses()
  const ref = useRef<HTMLDialogElement>(null)
  useEffect(() => ref.current?.showModal(), [])

  const results = useMemo((): Row[] => {
    const query = q.trim()
    const d: Row[] = (devices ?? [])
      .filter((x) => matches(query, x.name, x.asset_tag, x.host, lib.byId.get(x.model_id)?.model.name))
      .slice(0, 8)
      .map((x) => ({
        key: x.id,
        to: `/cihaz/${x.id}`,
        title: x.name,
        sub: [x.asset_tag, x.host].filter(Boolean).join(' · '),
        model: lib.byId.get(x.model_id)?.model,
        device: x,
      }))
    if (!query) return d
    const a: Row[] = (areas ?? [])
      .filter((x) => matches(query, x.name))
      .slice(0, 4)
      .map((x) => ({ key: x.id, to: `/fabrika?bolum=${x.id}`, title: x.name, sub: t('area') }))
    const m: Row[] = lib.entries
      .filter((e) => matches(query, e.vendor.name, e.family.name, e.model.name, e.model.order_code))
      .slice(0, 6)
      .map((e) => ({
        key: e.model.id,
        to: `/kutuphane?model=${e.model.id}`,
        title: e.model.name,
        sub: `${e.vendor.name} · ${t('nav_library')}`,
        model: e.model,
      }))
    return [...d, ...a, ...m]
  }, [q, devices, areas, lib, t])

  const open = (i: number) => {
    const r = results[i]
    if (r) {
      onClose()
      go(r.to)
    }
  }

  return (
    // biome-ignore lint/a11y/useKeyWithClickEvents: Escape closes the dialog
    <dialog
      ref={ref}
      onCancel={onClose}
      onClick={(e) => e.target === ref.current && onClose()}
      aria-label={t('search')}
      className="mx-auto mt-[12vh] w-[min(94vw,560px)] overflow-hidden rounded-xl border border-line bg-panel text-ink shadow-2xl"
    >
      <div className="flex items-center gap-2.5 border-b border-line px-4">
        <Search size={17} className="text-ink-3" />
        <input
          autoFocus
          value={q}
          onChange={(e) => {
            setQ(e.target.value)
            setAt(0)
          }}
          onKeyDown={(e) => {
            if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
              e.preventDefault()
              setAt((i) => Math.max(0, Math.min(results.length - 1, i + (e.key === 'ArrowDown' ? 1 : -1))))
            } else if (e.key === 'Enter') open(at)
          }}
          placeholder={t('search_hint')}
          aria-label={t('search_hint')}
          className="h-12 flex-1 bg-transparent outline-none placeholder:text-ink-3"
        />
      </div>
      <ul className="max-h-[52vh] overflow-y-auto p-1.5">
        {results.map((r, i) => (
          <li key={r.key}>
            <button
              type="button"
              onClick={() => open(i)}
              onPointerMove={() => setAt(i)}
              className={cx(
                'flex w-full items-center gap-3 rounded-md px-2.5 py-1.5 text-left',
                i === at && 'bg-accent-soft',
              )}
            >
              <span className="grid h-9 w-12 place-items-center">
                {r.model && (
                  <DeviceArt
                    model={r.model}
                    status={r.device ? (statuses.get(r.key) ?? null) : undefined}
                    fit={{ w: 48, h: 36 }}
                  />
                )}
              </span>
              <span className="min-w-0 flex-1">
                <span className="block truncate font-medium">{r.title}</span>
                <span className="block truncate text-[13px] text-ink-3">{r.sub}</span>
              </span>
              {r.device && <Mark c={shown(r.device, statuses.get(r.key))} />}
            </button>
          </li>
        ))}
        {!results.length && q && <li className="px-3 py-8 text-center text-ink-3">{t('search_empty', { q })}</li>}
      </ul>
    </dialog>
  )
}
