import { Download, HardDriveDownload, Plus, Radar, RefreshCw, X } from 'lucide-react'
import { useCallback, useMemo, useState } from 'react'
import { useAreas, useCan, useLibrary, useRetry } from '../api/queries'
import { useI18n } from '../i18n'
import { useAddress, useTypedText } from '../ui/address'
import { Button, Chip, Empty, ErrorNote, IconButton, Loading, SearchInput, Select } from '../ui/base'
import { Mark, URGENCY } from '../ui/device'
import { PageHead } from '../ui/Shell'
import { DeviceForm } from './device/DeviceForm'
import { AddMany } from './devices/AddMany'
import { downloadCsv } from './devices/csv'
import { DeviceTable } from './devices/DeviceTable'
import { FirstDevice } from './devices/FirstDevice'
import { type Row, useRows } from './devices/rows'
import { keyOf, type Task, useBatch } from './devices/useBatch'
import { areaOptions } from './factory/areas'

export function DevicesPage() {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const [params, change] = useAddress()
  const [q, setQ] = useTypedText('ara')
  const [adding, setAdding] = useState<'one' | 'many'>()
  const [picked, setPicked] = useState<ReadonlySet<string>>(new Set())
  const batch = useBatch()
  const retry = useRetry()
  const areas = useAreas().data ?? []
  const { vendors } = useLibrary()

  const condition = params.get('durum') ?? ''
  const area = params.get('bolum') ?? ''
  const vendor = params.get('marka') ?? ''
  const sort = params.get('sirala') ?? 'name'
  const found = useRows({ q: q.trim(), condition, area, vendor, sort })
  const { rows, total, ready, error } = found

  const pick = useCallback(
    (ids: string[], on: boolean) =>
      setPicked((old) => {
        const next = new Set(old)
        for (const id of ids) on ? next.add(id) : next.delete(id)
        return next
      }),
    [],
  )
  // Only what is on screen: nothing hidden by a filter is ever started.
  const chosen = useMemo(() => rows.filter((r) => picked.has(r.d.id)), [rows, picked])
  const clear = () => {
    setQ('')
    change({ ara: '', durum: '', bolum: '', marka: '' })
  }
  const all = [...found.states.values()].reduce((a, b) => a + b, 0)

  return (
    <>
      <PageHead
        title={t('nav_devices')}
        sub={
          total !== undefined &&
          (rows.length === total
            ? t('overview_n_devices', { n: total })
            : t('devices_of', { n: rows.length, all: total }))
        }
      >
        <Button onClick={() => downloadCsv(rows, t)} disabled={!rows.length} title={t('export_csv')}>
          <Download size={16} />
          <span className="max-sm:sr-only">{t('export_csv')}</span>
        </Button>
        {engineer && total !== 0 && (
          <>
            <Button onClick={() => setAdding('many')} title={t('many_title')}>
              <Radar size={16} />
              <span className="max-sm:sr-only">{t('many_open')}</span>
            </Button>
            <Button variant="primary" onClick={() => setAdding('one')}>
              <Plus size={16} />
              {t('add_device')}
            </Button>
          </>
        )}
      </PageHead>
      {error ? (
        <div className="px-5 sm:px-8">
          <ErrorNote error={error} onRetry={retry} />
        </div>
      ) : !ready ? (
        <Loading />
      ) : !total ? (
        <>
          {/* The rail that waits for the first device, as on the overview and in the areas */}
          <div aria-hidden="true" className="relative mx-auto mt-14 grid h-26 max-w-lg place-items-center">
            <span className="din-rail absolute inset-x-8 h-4" />
            <span className="hatched relative h-full w-20 rounded-lg bg-sheet" />
          </div>
          <Empty title={t('overview_empty_h')}>
            <FirstDevice />
          </Empty>
        </>
      ) : (
        <div className="px-5 pb-12 sm:px-8">
          <div className="flex flex-wrap items-center gap-2">
            <SearchInput value={q} onChange={setQ} placeholder={t('devices_search')} className="w-full sm:w-80" />
            <Select
              value={area}
              onChange={(e) => change({ bolum: e.target.value })}
              aria-label={t('area')}
              className="max-w-52 max-sm:flex-1"
            >
              <option value="">
                {t('areas')}: {t('all')}
              </option>
              {areaOptions(areas).map(({ area: a, depth }) => (
                <option key={a.id} value={a.id}>
                  {'\u2003'.repeat(depth) + a.name}
                </option>
              ))}
            </Select>
            <Select
              value={vendor}
              onChange={(e) => change({ marka: e.target.value })}
              aria-label={t('brand')}
              className="max-w-52 max-sm:flex-1"
            >
              <option value="">
                {t('brand')}: {t('all')}
              </option>
              {vendors
                .filter(({ vendor: v }) => v.id === vendor || found.vendors.has(v.id))
                .map(({ vendor: v }) => (
                  <option key={v.id} value={v.id}>
                    {v.name} ({found.vendors.get(v.id) ?? 0})
                  </option>
                ))}
            </Select>
          </div>
          {/* biome-ignore lint/a11y/useSemanticElements: a fieldset cannot scroll its content */}
          <div
            role="group"
            aria-label={t('condition')}
            className="mt-3 mb-4 flex gap-1.5 max-sm:-mx-5 max-sm:overflow-x-auto max-sm:px-5 max-sm:[scrollbar-width:none] sm:flex-wrap"
          >
            <Chip on={!condition} count={all} onClick={() => change({ durum: '' })}>
              {t('all')}
            </Chip>
            {URGENCY.filter((c) => c === condition || found.states.has(c)).map((c) => (
              <Chip
                key={c}
                on={c === condition}
                count={found.states.get(c) ?? 0}
                onClick={() => change({ durum: c === condition ? '' : c })}
              >
                <Mark c={c} size={12} className={c === condition ? 'text-current' : ''} />
                {t(`c_${c}`)}
              </Chip>
            ))}
          </div>
          {rows.length ? (
            <DeviceTable
              rows={rows}
              sort={sort}
              onSort={(v) => change({ sirala: v === 'name' ? '' : v })}
              picked={picked}
              onPick={pick}
              busy={batch.busy}
              failed={batch.failed}
              onRun={batch.run}
              selection={<Selection chosen={chosen} batch={batch} onClear={() => setPicked(new Set())} />}
            />
          ) : (
            <Empty title={t('devices_none')}>
              <Button onClick={clear}>{t('filters_clear')}</Button>
            </Empty>
          )}
        </div>
      )}
      {adding === 'one' && <DeviceForm onClose={() => setAdding(undefined)} />}
      {adding === 'many' && <AddMany onClose={() => setAdding(undefined)} />}
    </>
  )
}

/** What can be done with the chosen devices, and how far it is. */
function Selection({
  chosen,
  batch,
  onClear,
}: {
  chosen: Row[]
  batch: ReturnType<typeof useBatch>
  onClear: () => void
}) {
  const { t } = useI18n()
  const reachable = chosen.filter((r) => r.c !== 'none')
  const readable = chosen.filter((r) => r.reads && !r.job)
  const working = batch.busy.size > 0
  const waits = (task: Task, list: Row[]) => list.length > 0 && list.every((r) => batch.busy.has(keyOf(task, r.d.id)))
  const ids = (list: Row[]) => list.map((r) => r.d.id)
  return (
    <div className="flex h-full items-center gap-1.5 text-sm text-ink">
      <span role="status" className="mr-2 truncate font-medium tabular-nums">
        {working ? t('batch_progress', { n: batch.done, all: batch.total }) : t('picked_n', { n: chosen.length })}
      </span>
      <Button
        small
        disabled={!reachable.length}
        busy={waits('check', reachable)}
        onClick={() => batch.run('check', ids(reachable))}
        aria-label={t('check_now')}
        className="h-8"
      >
        <RefreshCw size={14} className={waits('check', reachable) ? 'animate-spin' : ''} />
        <span className="max-sm:sr-only">{t('check_now')}</span>
      </Button>
      <Button
        small
        disabled={!readable.length}
        busy={waits('backup', readable)}
        title={t('backup_only', { n: readable.length, all: chosen.length })}
        onClick={() => batch.run('backup', ids(readable))}
        className="h-8"
      >
        <HardDriveDownload size={14} />
        <span className="max-sm:sr-only">{t('backup_now')}</span>
        <span className="text-ink-3 tabular-nums">{readable.length}</span>
      </Button>
      <span className="min-w-0 truncate text-[13px] text-ink-3 max-lg:hidden">
        {readable.length < chosen.length && t('backup_only', { n: readable.length, all: chosen.length })}
      </span>
      <IconButton
        label={t('pick_none')}
        className="ml-auto"
        onClick={(e) => {
          // This bar goes away; the box that chooses all devices stands in the same line.
          e.currentTarget.closest('tr')?.querySelector('input')?.focus()
          onClear()
        }}
      >
        <X size={16} />
      </IconButton>
    </div>
  )
}
