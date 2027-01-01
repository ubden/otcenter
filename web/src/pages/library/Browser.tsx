import { useMemo, useState } from 'react'
import { type Entry, useLibrary } from '../../api/queries'
import { useI18n } from '../../i18n'
import { ErrorNote, Loading } from '../../ui/base'
import { DeviceArt } from '../../ui/device'
import { KindChips, NothingFound, SearchRow, VendorSelect } from './Filters'
import { Shelves } from './Shelves'
import { type Filter, NO_FILTER, nearest, sift } from './search'

/** The shelves with their filters in a small space, to pick a model for a device. */
export function LibraryBrowser({
  onPick,
  height,
  moving,
  first,
}: {
  onPick: (e: Entry) => void
  height?: string
  /** The model that is on its way to another place, see `Shelves`. */
  moving?: string
  /** What is known of the device already. */
  first?: Partial<Filter>
}) {
  const lib = useLibrary()
  const [filter, setFilter] = useState<Filter>({ ...NO_FILTER, ...first })
  const found = useMemo(() => sift(lib.entries, filter), [lib, filter])
  const change = (c: Partial<Filter>) => setFilter((f) => ({ ...f, ...c }))
  const props = { filter, onChange: change, found }
  return (
    <div className="flex min-h-0 flex-col gap-3" style={{ height }}>
      <div className="flex flex-wrap items-center gap-2">
        <div className="min-w-0 flex-1 max-sm:basis-full">
          <SearchRow {...props} />
        </div>
        <VendorSelect {...props} />
      </div>
      <KindChips {...props} />
      {/* A new search begins at the first shelf. */}
      <div key={JSON.stringify(filter)} className="-mx-6 min-h-0 flex-1 overflow-y-auto border-t border-line pt-6">
        {!lib.ready && (lib.error ? <ErrorNote error={lib.error} /> : <Loading />)}
        <Shelves
          families={found.families}
          scale={0.62}
          marked={[]}
          moving={moving}
          codes={/\d/.test(filter.q)}
          onPick={onPick}
        />
        {lib.ready && !found.total && (
          <NothingFound onChange={change}>
            <Relatives entries={nearest(lib.entries, filter.q)} onPick={onPick} />
          </NothingFound>
        )}
      </div>
    </div>
  )
}

/** Models whose order code begins like the one that was not found. */
export function Relatives({ entries, onPick }: { entries: Entry[]; onPick: (e: Entry) => void }) {
  const { t } = useI18n()
  if (!entries.length) return null
  return (
    <>
      <p className="text-ink-2">{t('lib_nearest')}</p>
      <ul className="flex flex-wrap items-end justify-center gap-x-3 gap-y-5">
        {entries.map((e) => (
          <li key={e.model.id}>
            <button
              type="button"
              onClick={() => onPick(e)}
              className="shelf-item flex flex-col items-center gap-2 rounded-xl px-3 py-2"
            >
              <span className="shelf-device">
                <DeviceArt model={e.model} fit={{ w: 150, h: 120, max: 0.8 }} />
              </span>
              <span className="text-[13px] font-medium">{e.model.name}</span>
              <span className="font-mono text-xs text-ink-3">{e.model.order_code}</span>
            </button>
          </li>
        ))}
      </ul>
    </>
  )
}
