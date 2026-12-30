import { ChevronRight } from 'lucide-react'
import { useEffect, useMemo, useState } from 'react'
import { Link } from 'react-router'
import { useDataFiles } from '../../../api/data'
import type { DataFile, DataKind, Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { matches } from '../../../text'
import { Button, cx, ErrorNote, Heading, Loading, SearchInput } from '../../../ui/base'
import { DAY } from '../../log/days'
import { useMoments } from '../../log/time'
import { fileSize } from '../history/words'
import { ChangeLine } from './ChangeLine'
import { partsOf, shownPath } from './names'

/** From this many on somebody looks for a name instead of reading the list. */
const MANY = 12

export function FileList({ device, kind, waits }: { device: Device; kind: DataKind; waits: boolean }) {
  const { t } = useI18n()
  const { date } = useMoments()
  const { files, total, error, more, loading, next } = useDataFiles(device.id, kind)
  const [query, setQuery] = useState('')
  // What is not here yet cannot be found.
  useEffect(() => {
    if (query && more && !loading && !error) next()
  }, [query, more, loading, error, next])
  const isRecipe = kind === 'recipe'
  const now = Date.now()
  const from = useMemo(() => Math.min(now - DAY, ...(files ?? []).flatMap((f) => f.dates.slice(-1))), [files])
  const found = files?.filter((f) => matches(query, f.path, shownPath(f.path)))
  return (
    <section>
      <Heading
        actions={
          total > MANY && (
            <SearchInput value={query} onChange={setQuery} placeholder={t('data_search')} className="w-full sm:w-64" />
          )
        }
      >
        {t(isRecipe ? 'data_recipes' : 'data_logs')}
        {total > 0 && <span className="ml-2 font-normal text-ink-3 tabular-nums">{total}</span>}
      </Heading>
      {!files ? (
        error ? (
          <ErrorNote error={error} onRetry={next} />
        ) : (
          <Loading className="px-0 py-3 sm:px-0" />
        )
      ) : !files.length ? (
        <p className="max-w-prose text-ink-2">
          {t(waits ? 'data_none_yet' : isRecipe ? 'data_none_recipes' : 'data_none_logs')}
        </p>
      ) : (
        <>
          {isRecipe && (
            <p
              aria-hidden="true"
              className="mb-1.5 hidden grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)_11rem_16px] gap-x-6 text-[13px] text-ink-3 md:grid"
            >
              <span className="col-start-2 flex justify-between">
                <span>{date(from)}</span>
                <span>{t('now')}</span>
              </span>
            </p>
          )}
          <ul className="divide-y divide-line border-y border-line">
            {found?.map((f) =>
              isRecipe ? (
                <Recipe key={f.id} device={device.id} file={f} from={from} to={now} />
              ) : (
                <Log key={f.id} device={device.id} file={f} />
              ),
            )}
          </ul>
          {!found?.length && !more && <p className="py-4 text-ink-2">{t('data_search_none', { q: query })}</p>}
          {more && (
            <Button className="mt-4" busy={loading} onClick={() => next()}>
              {t('data_older', { n: total - files.length })}
            </Button>
          )}
          {error && (
            <div className="mt-3">
              <ErrorNote error={error} onRetry={next} />
            </div>
          )}
        </>
      )}
    </section>
  )
}

const ROW =
  'group grid items-center gap-x-6 gap-y-1 py-3 transition-colors hover:bg-raised focus-visible:-outline-offset-2 sm:-mx-4 sm:rounded-xl sm:px-4'

function Name({ path }: { path: string }) {
  const { name, folder } = partsOf(path)
  return (
    <span className="min-w-0">
      <span className="block font-medium wrap-anywhere">{name}</span>
      {folder && <span className="block truncate font-mono text-[13px] text-ink-3">{folder}</span>}
    </span>
  )
}

const Arrow = () => (
  <ChevronRight
    size={16}
    aria-hidden="true"
    className="text-ink-3 transition-transform group-hover:translate-x-0.5 max-md:hidden"
  />
)

function Recipe({ device, file, from, to }: { device: string; file: DataFile; from: number; to: number }) {
  const { t, ago, when } = useI18n()
  const changed = file.contents > 1
  const at = file.latest?.at ?? file.fetched_at
  return (
    <li>
      <Link
        to={`/cihaz/${device}/veri/${file.id}`}
        viewTransition
        className={`${ROW} md:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)_11rem_16px]`}
      >
        <Name path={file.path} />
        {/* One dot alone says nothing on a phone, where the scale above is missing. */}
        <span className={cx('max-md:order-last max-md:my-1', !changed && file.gone_at === null && 'max-md:hidden')}>
          <ChangeLine file={file} from={from} to={to} />
        </span>
        <span className="text-[13px] text-ink-2" title={when(file.gone_at ?? at)}>
          <span className={changed && file.gone_at === null ? 'font-medium text-ink' : ''}>
            {file.gone_at !== null
              ? t('data_gone', { t: ago(file.gone_at) })
              : t(changed ? 'data_changed' : 'data_first', { t: ago(at) })}
          </span>
          <span className="block text-ink-3 max-md:ml-2 max-md:inline">
            {changed ? t('data_dates_n', { n: file.contents }) : t('data_unchanged')}
          </span>
        </span>
        <Arrow />
      </Link>
    </li>
  )
}

function Log({ device, file }: { device: string; file: DataFile }) {
  const { t, ago, when, locale } = useI18n()
  const size = file.latest?.size ?? file.size
  const row = (
    <>
      <Name path={file.path} />
      <span className="text-[13px] text-ink-2 tabular-nums md:text-right">
        {size !== null && fileSize(size, locale)}
      </span>
      <span className="text-[13px] text-ink-2" title={when(file.fetched_at)}>
        {t('data_fetched', { t: ago(file.fetched_at) })}
        {(file.gone_at !== null || !file.latest) && (
          <span className="block text-ink-3">{t(file.latest ? 'data_only_here' : 'data_let_go')}</span>
        )}
      </span>
    </>
  )
  const columns = 'md:grid-cols-[minmax(0,1fr)_6rem_11rem_16px]'
  return (
    <li>
      {file.latest ? (
        <Link to={`/cihaz/${device}/veri/${file.id}`} viewTransition className={`${ROW} ${columns}`}>
          {row}
          <Arrow />
        </Link>
      ) : (
        <div className={`grid items-center gap-x-6 gap-y-1 py-3 ${columns}`}>{row}</div>
      )}
    </li>
  )
}
