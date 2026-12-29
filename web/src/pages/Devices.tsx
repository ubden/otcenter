import { Download, Plus } from 'lucide-react'
import { useMemo, useState } from 'react'
import { useNavigate, useSearchParams } from 'react-router'
import { familyName, fullName, useAreas, useBackups, useCan, useDevices, useLibrary, useStatuses } from '../api/queries'
import { type Key, useI18n } from '../i18n'
import { matches } from '../text'
import { Button, cx, Empty, Input, Panel, Select } from '../ui/base'
import { DeviceArt, Mark, type Shown, StateLabel, shown, URGENCY } from '../ui/device'
import { PageHead } from '../ui/Shell'
import { DeviceForm } from './device/DeviceForm'
import { backupOf } from './device/HistoryTab'

type Column = 'name' | 'model' | 'area' | 'address' | 'condition' | 'last_seen' | 'last_backup'
const COLUMNS: Column[] = ['name', 'model', 'area', 'address', 'condition', 'last_seen', 'last_backup']

export function DevicesPage() {
  const { t, ago, locale } = useI18n()
  const go = useNavigate()
  const engineer = useCan('engineer')
  const [params, setParams] = useSearchParams()
  const condition = params.get('durum') ?? ''
  const [q, setQ] = useState('')
  const [area, setArea] = useState('')
  const [sort, setSort] = useState<{ by: Column; down: boolean }>({ by: 'name', down: false })
  const [adding, setAdding] = useState(false)
  const devices = useDevices().data
  const areas = useAreas().data ?? []
  const statuses = useStatuses()
  const lib = useLibrary()
  const backups = useBackups()

  const rows = useMemo(() => {
    const list = (devices ?? []).map((d) => {
      const s = statuses.get(d.id)
      const entry = lib.byId.get(d.model_id)
      return {
        d,
        s,
        entry,
        c: shown(d, s),
        name: d.name,
        model: entry ? fullName(entry) : d.model_id,
        area: areas.find((a) => a.id === d.area_id)?.name ?? '',
        address: d.host + (d.port ? `:${d.port}` : ''),
        backup: backupOf(backups.get(d.id)),
      }
    })
    const seen = (x: (typeof list)[number]) => x.s?.last_seen ?? 0
    const compare = (a: (typeof list)[number], b: (typeof list)[number]) => {
      if (sort.by === 'condition') return URGENCY.indexOf(a.c) - URGENCY.indexOf(b.c)
      if (sort.by === 'last_seen') return seen(b) - seen(a)
      if (sort.by === 'last_backup') return b.backup.at - a.backup.at
      return a[sort.by].localeCompare(b[sort.by], locale, { numeric: true })
    }
    return list
      .filter((x) => (!condition || x.c === condition) && (!area || x.d.area_id === area))
      .filter(
        (x) =>
          !q ||
          matches(
            q,
            x.name,
            x.model,
            x.area,
            x.address,
            x.d.asset_tag,
            x.s?.identity?.serial,
            x.entry?.model.order_code,
          ),
      )
      .sort((a, b) => compare(a, b) * (sort.down ? -1 : 1) || a.name.localeCompare(b.name, locale))
  }, [devices, statuses, lib, backups, areas, condition, area, q, sort, locale])

  const exportCsv = () => {
    // A leading apostrophe keeps spreadsheets from running a cell as a formula.
    const cell = (v: unknown) =>
      `"${String(v ?? '')
        .replace(/^[=+\-@\t\r]/, "'$&")
        .replaceAll('"', '""')}"`
    const head = [
      'name',
      'asset_tag',
      'brand',
      'model',
      'area',
      'address',
      'condition',
      'id_order_code',
      'id_serial',
      'id_firmware',
      'last_backup',
      'note',
    ] as const
    const lines = rows.map((x) =>
      [
        x.name,
        x.d.asset_tag,
        x.entry?.vendor.name,
        x.entry?.model.name,
        x.area,
        x.address,
        t(`c_${x.c}` as Key),
        x.s?.identity?.order_code ?? x.entry?.model.order_code,
        x.s?.identity?.serial,
        x.s?.identity?.firmware,
        x.backup.at ? new Date(x.backup.at).toISOString() : '',
        x.d.note,
      ]
        .map(cell)
        .join(';'),
    )
    const url = URL.createObjectURL(
      new Blob([`\ufeff${[head.map((h) => cell(t(h))).join(';'), ...lines].join('\r\n')}`], { type: 'text/csv' }),
    )
    const a = Object.assign(document.createElement('a'), { href: url, download: 'otcenter-envanter.csv' })
    a.click()
    URL.revokeObjectURL(url)
  }

  return (
    <>
      <PageHead title={t('nav_devices')} sub={t('overview_n_devices', { n: rows.length })}>
        <Button onClick={exportCsv} disabled={!rows.length}>
          <Download size={16} />
          {t('export_csv')}
        </Button>
        {engineer && (
          <Button variant="primary" onClick={() => setAdding(true)}>
            <Plus size={16} />
            {t('add_device')}
          </Button>
        )}
      </PageHead>
      <div className="flex flex-wrap gap-2 px-5 pb-3">
        <Input
          value={q}
          onChange={(e) => setQ(e.target.value)}
          placeholder={t('search')}
          aria-label={t('search')}
          type="search"
          className="max-w-64"
        />
        <Select value={area} onChange={(e) => setArea(e.target.value)} aria-label={t('area')} className="max-w-48">
          <option value="">
            {t('areas')}: {t('all')}
          </option>
          {areas.map((a) => (
            <option key={a.id} value={a.id}>
              {a.name}
            </option>
          ))}
        </Select>
        <Select
          value={condition}
          onChange={(e) => setParams(e.target.value ? { durum: e.target.value } : {})}
          aria-label={t('condition')}
          className="max-w-48"
        >
          <option value="">
            {t('condition')}: {t('all')}
          </option>
          {URGENCY.map((c: Shown) => (
            <option key={c} value={c}>
              {t(`c_${c}` as Key)}
            </option>
          ))}
        </Select>
      </div>
      <div className="px-5 pb-6">
        <Panel className="overflow-x-auto">
          <table className="w-full text-left">
            <thead className="text-[13px] text-ink-3">
              <tr className="border-b border-line">
                <th className="w-24" />
                {COLUMNS.map((c) => (
                  <th
                    key={c}
                    aria-sort={sort.by === c ? (sort.down ? 'descending' : 'ascending') : undefined}
                    className="px-3 py-1 font-medium"
                  >
                    <button
                      type="button"
                      className={cx('py-1 text-left hover:text-ink', sort.by === c && 'text-ink')}
                      onClick={() => setSort({ by: c, down: sort.by === c && !sort.down })}
                    >
                      {t(c)}
                      {sort.by === c && (sort.down ? ' ↓' : ' ↑')}
                    </button>
                  </th>
                ))}
              </tr>
            </thead>
            <tbody className="divide-y divide-line">
              {rows.map((x) => (
                <tr key={x.d.id} onClick={() => go(`/cihaz/${x.d.id}`)} className="cursor-pointer hover:bg-raised">
                  <td className="py-1.5 pl-3">
                    <span className="grid h-11 w-20 place-items-center">
                      <DeviceArt model={x.entry?.model} status={x.s ?? null} fit={{ w: 80, h: 44 }} />
                    </span>
                  </td>
                  <td className="px-3">
                    <a
                      href={`/cihaz/${x.d.id}`}
                      onClick={(e) => {
                        e.preventDefault()
                        e.stopPropagation()
                        go(`/cihaz/${x.d.id}`)
                      }}
                      className="font-medium"
                    >
                      {x.name}
                    </a>
                    <span className="block text-[13px] text-ink-3">{x.d.asset_tag}</span>
                  </td>
                  <td className="px-3">
                    {x.model}
                    <span className="block text-[13px] text-ink-3">{x.entry && familyName(x.entry)}</span>
                  </td>
                  <td className="px-3">{x.area}</td>
                  <td className="px-3 font-mono text-[13px]">{x.address}</td>
                  <td className="px-3 whitespace-nowrap">
                    <StateLabel c={x.c} />
                  </td>
                  <td className="px-3 whitespace-nowrap text-ink-2">{x.s?.last_seen ? ago(x.s.last_seen) : '–'}</td>
                  <td className="px-3 whitespace-nowrap text-ink-2">
                    <span className="inline-flex items-center gap-1.5">
                      {x.backup.failed && <Mark c="warning" />}
                      {x.backup.at ? ago(x.backup.at) : t('none')}
                    </span>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
          {devices && !rows.length && <Empty title={t('devices_none')} />}
        </Panel>
      </div>
      {adding && <DeviceForm onClose={() => setAdding(false)} />}
    </>
  )
}
