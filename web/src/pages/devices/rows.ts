import { useMemo } from 'react'
import {
  type Entry,
  fullName,
  useAreas,
  useBackupList,
  useDevices,
  useDrivers,
  useJobs,
  useLibrary,
  useOfStatuses,
  useStatuses,
} from '../../api/queries'
import type { Device, DeviceStatus, Job } from '../../api/types'
import { useI18n } from '../../i18n'
import { matches } from '../../text'
import { type Shown, shown, URGENCY } from '../../ui/device'
import { backupOf, type Changed, programOf, wayOf } from '../device/history/way'
import { isReporter } from '../device/values/readings'
import { within } from '../factory/areas'

export const COLUMNS = ['name', 'condition', 'model', 'area', 'address', 'last_seen', 'last_backup'] as const
export type Column = (typeof COLUMNS)[number]

/** What is known about a device apart from its state, which comes anew all the time. */
export interface Known {
  d: Device
  entry: Entry | undefined
  model: string
  area: string
  address: string
  protocol: string
  /**
   * When the stored program was last known to be right, 0 for never. Nothing while that is not
   * known, and for a sensor, which has no program.
   */
  backupAt: number | undefined
  backupFailed: boolean
  /** Another program was seen in the device since then. */
  changed: Changed
  /** OTCenter can fetch its program over the network by itself. */
  reads: boolean
  /** A backup that is waiting or running. */
  job: Job | undefined
}

export interface Row extends Known {
  s: DeviceStatus | undefined
  c: Shown
}

interface Wanted {
  q: string
  condition: string
  area: string
  vendor: string
  /** A column, with a minus for the other way round. */
  sort: string
}

const count = <K>(list: Row[], key: (r: Row) => K) => {
  const out = new Map<K, number>()
  for (const r of list) out.set(key(r), (out.get(key(r)) ?? 0) + 1)
  return out
}

/** All devices, in the order of the server, without their states. */
export function useKnown() {
  const devices = useDevices()
  const areas = useAreas().data
  const lib = useLibrary()
  const backups = useBackupList().data
  const drivers = useDrivers().data
  const jobs = useJobs().data

  const rows = useMemo<Known[]>(() => {
    const names = new Map(areas?.map((a) => [a.id, a.name]))
    const byDriver = new Map(drivers?.map((d) => [d.id, d]))
    const active = new Map(jobs?.filter((j) => j.kind === 'backup' && !j.finished_at).map((j) => [j.device_id, j]))
    const stored = new Map(backups?.map((b) => [b.device_id, b]))
    return (devices.data ?? []).map((d) => {
      const entry = lib.byId.get(d.model_id)
      const driver = byDriver.get(d.driver ?? '')
      const backup = backupOf(stored.get(d.id))
      return {
        d,
        entry,
        model: entry ? fullName(entry) : d.model_id,
        area: names.get(d.area_id) ?? '',
        address: d.host + (d.port ? `:${d.port}` : ''),
        protocol: driver?.name ?? '',
        backupAt: backups && (backup.at || !isReporter(entry, d.driver) ? backup.at : undefined),
        backupFailed: backup.failed,
        changed: backup.changed,
        reads: wayOf(byDriver.get(programOf(d).driver ?? ''), programOf(d).options) === 'alone',
        job: active.get(d.id),
      }
    })
  }, [devices.data, areas, lib, backups, drivers, jobs])
  return { rows, total: devices.data?.length, error: devices.error ?? lib.error, ready: !!devices.data && lib.ready }
}

const serialsOf = (statuses: Map<string, DeviceStatus>) =>
  Object.fromEntries([...statuses].map(([id, s]) => [id, s.identity?.serial]))

/** The devices that a search finds, all of them without one. Looked for again when a name changes, not a state. */
export function useFound(q: string, all: Known[]) {
  const serials = useOfStatuses(serialsOf)
  return useMemo(() => {
    const fields = ({ d, model, area, address, entry }: Known) => [
      d.name,
      model,
      area,
      address,
      d.asset_tag,
      serials?.[d.id],
      entry?.model.order_code,
    ]
    return q ? all.filter((r) => matches(q, ...fields(r))) : all
  }, [q, all, serials])
}

export function withState(r: Known, statuses: Map<string, DeviceStatus>): Row {
  const s = statuses.get(r.d.id)
  return { ...r, s, c: shown(r.d, s) }
}

/** The devices that pass the filters, in order, and what each state and vendor would show. */
export function useRows({ q, condition, area, vendor, sort }: Wanted) {
  const { locale } = useI18n()
  const areas = useAreas().data
  const statuses = useStatuses()
  const { rows: all, ...known } = useKnown()
  const found = useFound(q, all)

  const result = useMemo(() => {
    const inside = area && areas ? within(areas, area) : undefined
    const base = found.filter((r) => !inside || inside.has(r.d.area_id)).map((r) => withState(r, statuses))
    const ofVendor = (r: Row) => !vendor || r.entry?.vendor.id === vendor
    const ofState = (r: Row) => !condition || r.c === condition
    const by = sort.replace('-', '') as Column
    const text = (r: Row) => (by === 'name' ? r.d.name : by === 'model' || by === 'area' ? r[by] : r.address)
    // One collator for all: making one for each comparison takes longer than everything else here.
    const order = new Intl.Collator(locale, { numeric: true })
    const compare = (a: Row, b: Row) => {
      if (by === 'condition') return URGENCY.indexOf(a.c) - URGENCY.indexOf(b.c)
      if (by === 'last_seen') return (b.s?.last_seen ?? 0) - (a.s?.last_seen ?? 0)
      if (by === 'last_backup') return (b.backupAt ?? 0) - (a.backupAt ?? 0)
      return order.compare(text(a), text(b))
    }
    const way = sort.startsWith('-') ? -1 : 1
    return {
      rows: base
        .filter((r) => ofVendor(r) && ofState(r))
        .sort((a, b) => compare(a, b) * way || order.compare(a.d.name, b.d.name)),
      states: count(base.filter(ofVendor), (r) => r.c),
      vendors: count(base.filter(ofState), (r) => r.entry?.vendor.id),
    }
  }, [found, statuses, areas, condition, area, vendor, sort, locale])

  return { ...result, ...known }
}
