import { Link } from 'react-router'
import { useDevices, useLibrary, useStatuses } from '../../api/queries'
import type { Area } from '../../api/types'
import { useI18n } from '../../i18n'
import { usePrefs } from '../../prefs'
import { DeviceArt, Mark, shown } from '../../ui/device'
import { areaOptions, within } from './areas'

/** The devices of each area standing on their rail, at true relative size. */
export function Sections({ area, areas }: { area: Area; areas: Area[] }) {
  const { t } = useI18n()
  const { scale, set } = usePrefs()
  const devices = useDevices().data ?? []
  const statuses = useStatuses()
  const lib = useLibrary()
  const ids = within(areas, area.id)
  const sections = areaOptions(areas).filter((x) => ids.has(x.area.id))

  return (
    <div className="h-full overflow-y-auto">
      <label className="flex items-center justify-end gap-2 px-5 pt-3 text-[13px] text-ink-2">
        {t('drawing_size')}
        <input
          type="range"
          min={0.4}
          max={1.6}
          step={0.05}
          value={scale}
          onChange={(e) => set({ scale: Number(e.target.value) })}
          className="w-32 accent-accent"
        />
      </label>
      <div className="flex flex-col gap-4 p-5 pt-2">
        {sections.map(({ area: a }) => {
          const list = devices.filter((d) => d.area_id === a.id)
          if (!list.length && !a.parent_id && sections.length > 1) return null
          return (
            <section key={a.id} className="rounded-lg border border-line bg-panel">
              <h2 className="px-4 pt-3 font-semibold">{a.name}</h2>
              {list.length ? (
                <ul className="flex flex-wrap items-stretch gap-y-4 px-4 pt-3 pb-4">
                  {list.map((d) => {
                    const c = shown(d, statuses.get(d.id))
                    return (
                      <li key={d.id} className="relative flex min-w-36 flex-1 flex-col">
                        <Link to={`/cihaz/${d.id}`} className="group flex h-full flex-col">
                          <span className="relative grid flex-1 place-items-center px-3 py-2">
                            <span className="din-rail absolute inset-x-0 top-1/2 h-4 -translate-y-1/2 rounded-none" />
                            <DeviceArt
                              model={lib.byId.get(d.model_id)?.model}
                              status={statuses.get(d.id) ?? null}
                              scale={scale}
                              className="relative"
                            />
                          </span>
                          <span className="flex items-center justify-center gap-1.5 px-2">
                            <Mark c={c} />
                            <span className="truncate font-medium group-hover:underline">{d.name}</span>
                          </span>
                          <span className="text-center text-[13px] text-ink-3">
                            {[d.asset_tag, d.host].filter(Boolean).join(' · ')}
                          </span>
                        </Link>
                      </li>
                    )
                  })}
                </ul>
              ) : (
                <p className="px-4 pt-1 pb-4 text-ink-3">{t('section_empty')}</p>
              )}
            </section>
          )
        })}
      </div>
    </div>
  )
}
