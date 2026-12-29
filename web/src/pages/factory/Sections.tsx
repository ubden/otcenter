import { useEffect, useMemo, useRef, useState } from 'react'
import { api } from '../../api/client'
import { queryClient, useCan, useChange, useDevices, usePlacements } from '../../api/queries'
import type { Area, Device, Placement } from '../../api/types'
import { useI18n } from '../../i18n'
import { usePrefs } from '../../prefs'
import { cx, ErrorNote } from '../../ui/base'
import { DeviceForm } from '../device/DeviceForm'
import { useAreaStates } from './AreaNav'
import { areaOptions, trail, within } from './areas'
import { DeviceMenu, type MenuAt } from './DeviceMenu'
import { ISLAND } from './island'
import { SectionRow } from './SectionRow'
import { Moved } from './tools'
import { useDragging } from './useDragging'
import { useStable } from './useStable'

/** Where a device was before it was moved to another area. */
interface Before {
  device: Device
  placements: Placement[]
}

/** The plant area by area, each on its own rails. Here devices change their area. */
export function Sections({ area, areas }: { area: Area; areas: Area[] }) {
  const { t } = useI18n()
  const { scale, set } = usePrefs()
  const engineer = useCan('engineer')
  const devices = useDevices().data
  const placements = usePlacements().data
  const states = useAreaStates(areas)
  const page = useRef<HTMLDivElement>(null)
  const [menu, setMenu] = useState<MenuAt>()
  const [adding, setAdding] = useState<string>()
  const [said, setSaid] = useState<Before & { text: string }>()

  const change = useChange(
    async ({ device, places }: { device: Device; places: Placement[] }) => {
      await api('PUT', `/devices/${device.id}`, device)
      if (places.length) await api('POST', '/placements', places)
    },
    'devices',
    'placements',
  )
  const put = (device: Device, places: Placement[] = []) => {
    // Shown at once; a refused move goes back to what the server says.
    queryClient.setQueryData<Device[]>(['devices'], (old) => old?.map((d) => (d.id === device.id ? device : d)))
    change.mutate({ device, places }, { onError: () => queryClient.invalidateQueries({ queryKey: ['devices'] }) })
  }
  const move = (device: Device, to: string) => {
    if (device.area_id === to) return
    // The server forgets places on plans the device does not belong to any more.
    const stays = new Set(trail(areas, to).map((a) => a.id))
    const lost = (placements ?? []).filter((p) => p.device_id === device.id && !stays.has(p.area_id))
    const name = areas.find((a) => a.id === to)?.name ?? ''
    put({ ...device, area_id: to })
    setSaid({ device, placements: lost, text: t('section_moved', { name: device.name, area: name }) })
  }
  // A device moved by its menu leaves its old place together with the focus.
  useEffect(() => {
    if (!said || document.activeElement !== document.body) return
    page.current?.querySelector<HTMLElement>(`[data-device="${said.device.id}"] a`)?.focus()
  }, [said])
  const undo = useStable(() => {
    if (said) put(said.device, said.placements)
    setSaid(undefined)
  })

  useEffect(() => {
    if (!said) return
    const press = (e: KeyboardEvent) => {
      const typing = (e.target as HTMLElement).matches?.('input:not([type=range]), textarea')
      if (typing || !(e.ctrlKey || e.metaKey) || e.key.toLowerCase() !== 'z') return
      e.preventDefault()
      undo()
    }
    addEventListener('keydown', press)
    return () => removeEventListener('keydown', press)
  }, [said, undo])

  const { ghost, dragged, over, grip } = useDragging(page, (device, to) => move(device, to))

  const rows = useMemo(() => {
    const ids = within(areas, area.id)
    const list = areaOptions(areas).filter((x) => ids.has(x.area.id))
    const top = list[0]?.depth ?? 0
    const last = (a: Area) => areas.filter((x) => x.parent_id === a.parent_id).at(-1)?.id === a.id
    return list.map(({ area: a, depth }) => ({
      area: a,
      depth: depth - top,
      /** Which of the lines from above go on below this row. */
      lines: trail(areas, a.id)
        .slice(top + 1)
        .map((x) => !last(x)),
      parts: areas.filter((x) => x.parent_id === a.id).length,
      devices: (devices ?? []).filter((d) => d.area_id === a.id),
    }))
  }, [areas, area.id, devices])

  // Another area starts at its top
  useEffect(() => {
    page.current?.scrollTo(0, 0)
  }, [area.id])

  return (
    <div className="relative h-full">
      <div
        ref={page}
        onScroll={() => menu && setMenu(undefined)}
        className="h-full overflow-y-auto overscroll-contain px-4 pt-24 pb-24 max-md:pt-34 sm:px-7"
      >
        {rows.map((r) => (
          <SectionRow
            key={r.area.id}
            {...r}
            state={states.get(r.area.id)}
            scale={scale}
            dragged={dragged}
            over={over === r.area.id && dragged?.area_id !== r.area.id}
            grip={engineer && rows.length > 1 ? grip : undefined}
            onMenu={setMenu}
            onAddDevice={engineer ? () => setAdding(r.area.id) : undefined}
          />
        ))}
      </div>

      <label
        data-island
        className={cx(ISLAND, 'absolute bottom-4 left-4 z-10 flex h-10 items-center gap-2.5 px-3.5 text-[13px]')}
      >
        <span className="text-ink-2">{t('drawing_size')}</span>
        <input
          type="range"
          min={0.4}
          max={1.6}
          step={0.05}
          value={scale}
          onChange={(e) => set({ scale: Number(e.target.value) })}
          className="w-32 accent-ink"
        />
      </label>
      <div className="pointer-events-none absolute inset-x-0 bottom-4 z-20 flex flex-col items-center gap-2 px-3 max-sm:bottom-17">
        <ErrorNote error={change.error} />
        {said && !change.error && (
          <Moved text={said.text} said={said} onUndo={undo} onDone={() => setSaid(undefined)} />
        )}
      </div>
      <div ref={ghost} aria-hidden="true" className="plan-ghost" hidden />
      {menu && <DeviceMenu at={menu} areas={areas} onMove={move} onClose={() => setMenu(undefined)} />}
      {adding && <DeviceForm areaId={adding} onClose={() => setAdding(undefined)} />}
    </div>
  )
}
