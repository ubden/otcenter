import { useMemo, useRef } from 'react'
import { type Entry, useDevices, useLibrary } from '../../api/queries'
import { MARGIN } from '../../drawings'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { DeviceArt } from '../../ui/device'
import { useWidth } from '../../ui/scroll'
import { DISPLAY } from '../../ui/stage'

const HEIGHT = 250
const GAP = 30
/** Room for a name below a small device. */
const NAME = 112

/** Before a model is chosen: the models the plant has already, or one of each kind while it is empty. */
export function Welcome({ moving, onPick }: { moving?: string; onPick: (e: Entry) => void }) {
  const { t } = useI18n()
  const lib = useLibrary()
  const devices = useDevices().data
  const box = useRef<HTMLDivElement>(null)
  const room = useWidth(box)

  const { own, list } = useMemo(() => {
    const count = new Map<string, number>()
    for (const d of devices ?? []) count.set(d.model_id, (count.get(d.model_id) ?? 0) + 1)
    const own = [...count].flatMap(([id, n]) => {
      const entry = lib.byId.get(id)
      return entry ? [{ entry, n }] : []
    })
    own.sort((a, b) => b.n - a.n)
    const kinds = [...new Map(lib.entries.map((e) => [e.family.class, e])).values()]
    return { own: own.length, list: own.length ? own.slice(0, 7) : kinds.map((entry) => ({ entry, n: 0 })) }
  }, [devices, lib])

  const scale = useMemo(() => {
    const widths = list.map((x) => x.entry.model.size.width + 2 * MARGIN)
    const row = (k: number) => widths.reduce((sum, w) => sum + Math.max(NAME, w * k) + GAP, -GAP)
    let k = Math.min(1.5, HEIGHT / Math.max(1, ...list.map((x) => x.entry.model.size.height + 2 * MARGIN)))
    // One row while the small ones stay readable, then a second one.
    while (k > 0.55 && row(k) > room) k -= 0.05
    return Math.min(k, room / Math.max(1, ...widths))
  }, [list, room])
  return (
    <div className="flex flex-1 flex-col justify-between gap-10">
      <div>
        <h1 className={DISPLAY}>
          {t('lib_hello', {
            n: lib.entries.length,
            v: lib.vendors.filter(({ vendor }) => vendor.id !== 'generic').length,
          })}
        </h1>
        <p className="mt-2 text-ink-2">{t(own ? 'lib_hello_own' : 'lib_hello_empty')}</p>
      </div>
      <div ref={box} className="relative">
        <ul className="flex flex-wrap items-end justify-center gap-y-8" style={{ columnGap: GAP }}>
          {room > 0 &&
            list.map(({ entry, n }, i) => (
              <li key={entry.model.id} className="stage-in max-w-full" style={{ '--i': i } as React.CSSProperties}>
                <button
                  type="button"
                  onClick={() => onPick(entry)}
                  className="shelf-item flex max-w-full flex-col items-center rounded-xl outline-offset-4"
                >
                  <span
                    className={cx('shelf-device', 'stage-calm')}
                    style={moving === entry.model.id ? { viewTransitionName: 'library-model' } : undefined}
                  >
                    <DeviceArt model={entry.model} scale={scale} />
                  </span>
                  <span className="mt-4 max-w-40 text-[13px] font-medium text-ink-2">{entry.model.name}</span>
                  <span className="text-xs text-ink-3">
                    {n ? t('overview_n_devices', { n }) : t(`k_${entry.family.class}`)}
                  </span>
                </button>
              </li>
            ))}
        </ul>
      </div>
    </div>
  )
}
