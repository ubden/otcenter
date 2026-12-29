import { type KeyboardEvent, useLayoutEffect, useRef } from 'react'
import { Link } from 'react-router'
import { useCan, usePlacements } from '../../api/queries'
import type { Area, Device } from '../../api/types'
import { useI18n } from '../../i18n'
import { cx, MenuItem } from '../../ui/base'
import { areaOptions, trail } from './areas'

export interface MenuAt {
  device: Device
  /** The button that opened the menu. */
  box: DOMRect
}

const ITEM = 'flex items-center rounded-lg px-2.5 py-1.5 hover:bg-raised'

/** What can be done with a device in its area. The browser closes it on Escape and on a click outside. */
export function DeviceMenu({
  at: { device, box },
  areas,
  onMove,
  onClose,
}: {
  at: MenuAt
  areas: Area[]
  onMove: (d: Device, area: string) => void
  onClose: () => void
}) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const placements = usePlacements().data ?? []
  const ref = useRef<HTMLDivElement>(null)
  // The plan of its own area, or the nearest one above on which it stands
  const plan = trail(areas, device.area_id)
    .reverse()
    .find((a) => placements.some((p) => p.area_id === a.id && p.device_id === device.id))

  useLayoutEffect(() => {
    const el = ref.current
    if (!el) return
    el.showPopover()
    const { width, height } = el.getBoundingClientRect()
    el.style.left = `${Math.max(8, Math.min(box.right - width, innerWidth - width - 8))}px`
    el.style.top = `${Math.max(8, Math.min(box.bottom + 4, innerHeight - height - 8))}px`
    el.querySelector<HTMLElement>('a, button')?.focus({ preventScroll: true })
  }, [box])

  const walk = (e: KeyboardEvent) => {
    const by = e.key === 'ArrowDown' ? 1 : e.key === 'ArrowUp' ? -1 : 0
    if (!by) return
    e.preventDefault()
    const items = [...ref.current!.querySelectorAll<HTMLElement>('a, button:not(:disabled)')]
    items[(items.indexOf(document.activeElement as HTMLElement) + by + items.length) % items.length]?.focus()
  }
  return (
    // biome-ignore lint/a11y/useSemanticElements: no element of HTML is a menu of actions
    <div
      ref={ref}
      role="group"
      popover="auto"
      aria-label={device.name}
      onToggle={(e) => e.newState === 'closed' && onClose()}
      onKeyDown={walk}
      className="fixed inset-auto m-0 max-h-[min(70vh,460px)] w-60 flex-col overflow-y-auto rounded-xl border border-line bg-panel p-1 text-ink shadow-pop open:flex"
    >
      <Link to={`/cihaz/${device.id}`} viewTransition className={ITEM}>
        {t('look_open')}
      </Link>
      {plan && (
        <Link to={`/fabrika?bolum=${plan.id}&cihaz=${device.id}`} className={ITEM}>
          {t('show_on_plan')}
        </Link>
      )}
      {engineer && (
        <>
          <p className="mt-1 border-t border-line px-2.5 pt-2 pb-1 text-[13px] text-ink-3">{t('section_move')}</p>
          {areaOptions(areas).map(({ area, depth }) => (
            <MenuItem
              key={area.id}
              disabled={area.id === device.area_id}
              aria-current={area.id === device.area_id}
              style={{ paddingLeft: 10 + depth * 16 }}
              className={cx(area.id === device.area_id && 'font-semibold')}
              onClick={() => {
                onMove(device, area.id)
                ref.current?.hidePopover()
              }}
            >
              <span className="truncate">{area.name}</span>
            </MenuItem>
          ))}
        </>
      )}
    </div>
  )
}
