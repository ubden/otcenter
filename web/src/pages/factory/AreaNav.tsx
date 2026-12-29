import { ChevronRight, ListTree, Plus } from 'lucide-react'
import { useEffect, useMemo, useRef } from 'react'
import { useCan, useDevices, useStatuses } from '../../api/queries'
import type { Area } from '../../api/types'
import { useI18n } from '../../i18n'
import { cx, IconButton, Menu, MenuItem } from '../../ui/base'
import { alarming, Mark, type Shown, shown, worst } from '../../ui/device'
import { areaOptions, trail, within } from './areas'

/** Number of devices and worst state of every area, with everything below it. */
export function useAreaStates(areas: Area[]) {
  const devices = useDevices().data
  const statuses = useStatuses()
  return useMemo(() => {
    const out = new Map<string, { n: number; c: Shown }>()
    for (const a of areas) {
      const ids = within(areas, a.id)
      const list = (devices ?? []).filter((d) => ids.has(d.area_id))
      out.set(a.id, { n: list.length, c: worst(list.map((d) => shown(d, statuses.get(d.id)))) })
    }
    return out
  }, [areas, devices, statuses])
}

/**
 * One level of the plant at a time: the way down to it, then the areas on it. The list
 * at the front shows all levels at once.
 */
export function AreaNav({
  area,
  areas,
  onArea,
  onAdd,
}: {
  area: Area
  areas: Area[]
  onArea: (id: string) => void
  onAdd: () => void
}) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const states = useAreaStates(areas)
  const row = useRef<HTMLDivElement>(null)
  const way = trail(areas, area.id)
  // An area without parts keeps showing its neighbours.
  const level = areas.some((a) => a.parent_id === area.id) || way.length === 1 ? way : way.slice(0, -1)
  const parts = areas.filter((a) => a.parent_id === level.at(-1)?.id)

  // The chosen area stays in view, also when the row gets narrower.
  useEffect(() => {
    const chip = row.current?.querySelector('[aria-current=true]')
    if (!row.current || !chip) return
    const watch = new ResizeObserver(() => chip.scrollIntoView({ inline: 'nearest', block: 'nearest' }))
    watch.observe(row.current)
    watch.observe(chip)
    return () => watch.disconnect()
  }, [area.id])

  /** The mark of an area; trouble is also said to people who do not see it. */
  const mark = (a: Area) => {
    const c = states.get(a.id)?.c ?? 'none'
    return (
      <>
        <Mark c={c} size={12} />
        {alarming(c) && <span className="sr-only">{t(`c_${c}`)}</span>}
      </>
    )
  }
  const entry = (a: Area) => (
    <button
      key={a.id}
      type="button"
      aria-current={a.id === area.id}
      onClick={() => onArea(a.id)}
      className={cx(
        'inline-flex h-8 shrink-0 items-center gap-1.5 rounded-[10px] px-2.5 font-medium whitespace-nowrap transition-colors',
        a.id === area.id ? 'bg-ink text-panel' : 'text-ink-2 hover:bg-ink/6 hover:text-ink',
      )}
    >
      {mark(a)}
      {a.parent_id ? a.name : t('whole_plant')}
    </button>
  )
  return (
    <nav aria-label={t('areas')} className="flex min-w-0 items-center">
      <Menu
        start
        trigger={(open, toggle) => (
          <IconButton label={t('areas_all')} aria-haspopup="true" aria-expanded={open} onClick={toggle}>
            <ListTree size={16} />
          </IconButton>
        )}
      >
        <div className="max-h-[min(60vh,460px)] w-72 max-w-[80vw] overflow-y-auto">
          {areaOptions(areas).map(({ area: a, depth }) => (
            <MenuItem
              key={a.id}
              aria-current={a.id === area.id}
              onClick={() => onArea(a.id)}
              className={cx('w-full', a.id === area.id && 'bg-raised font-semibold')}
              style={{ paddingLeft: 10 + depth * 18 }}
            >
              {mark(a)}
              <span className="min-w-0 flex-1 truncate">{a.name}</span>
              <span className="text-[13px] font-normal text-ink-3 tabular-nums">{states.get(a.id)?.n}</span>
            </MenuItem>
          ))}
        </div>
      </Menu>
      <div
        ref={row}
        onWheel={(e) => {
          if (!e.shiftKey) e.currentTarget.scrollLeft += e.deltaY
        }}
        className="fade-x -ml-1.5 flex min-w-0 items-center gap-0.5 overflow-x-auto px-3.5 [scroll-padding-inline:16px] [scrollbar-width:none]"
      >
        {level.map((a, i) => (
          <span key={a.id} className="flex shrink-0 items-center">
            {i > 0 && <ChevronRight size={14} className="text-ink-3" aria-hidden="true" />}
            {entry(a)}
          </span>
        ))}
        {parts.length > 0 && <span aria-hidden="true" className="mx-1 h-4 w-px shrink-0 bg-line-strong" />}
        {parts.map(entry)}
      </div>
      {engineer && (
        <IconButton label={t('add_area')} onClick={onAdd}>
          <Plus size={16} />
        </IconButton>
      )}
    </nav>
  )
}
