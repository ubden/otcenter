import type { AuditEntry, BackupState, Device, DeviceStatus, Event, Job, Live, Severity, User } from '../api/types'
import type { Base } from './recorded'
import { missing } from './refusal'

const hex = (n: number) =>
  Math.floor(Math.random() * 16 ** n)
    .toString(16)
    .padStart(n, '0')
/** Like the ids of the server: they begin with the time, so newer ones come later. */
export const newId = () => Date.now().toString(16).padStart(12, '0') + hex(10) + hex(10)

/** Everything the server would keep on its disk. Here it lives as long as the page. */
export class World {
  readonly since = Date.now()
  user: User | null
  areas: Base['areas']
  devices: Device[]
  placements: Base['placements']
  status: Map<string, DeviceStatus>
  backups: Map<string, BackupState>
  jobs: Job[]
  /** The newest first. */
  events: Event[]
  /** What the visitor did, the newest first. Counted from one, because the recorded entries come before it. */
  audit: AuditEntry[] = []
  ways: string[]
  /** Drawings of floors that the visitor has chosen, by their hash. */
  readonly plans = new Map<string, Blob>()
  private listeners = new Set<(m: Live) => void>()

  constructor(readonly base: Base) {
    const copy = structuredClone(base)
    this.user = copy.state.user
    this.areas = copy.areas
    this.devices = copy.devices
    this.placements = copy.placements
    this.status = new Map(copy.status.map((s) => [s.device_id, s]))
    this.backups = new Map(copy.backups.map((b) => [b.device_id, b]))
    this.jobs = copy.jobs
    this.events = copy.events
    this.ways = copy.ways
  }

  listen(hear: (m: Live) => void) {
    this.listeners.add(hear)
    return () => void this.listeners.delete(hear)
  }

  publish(m: Live) {
    for (const hear of this.listeners) hear(m)
  }

  device(id: string): Device {
    const d = this.devices.find((x) => x.id === id)
    if (!d) throw missing('device')
    return d
  }

  event(device_id: string | null, kind: string, severity: Severity, data: Event['data']) {
    const id = (this.events[0]?.id ?? 0) + 1
    const e: Event = {
      id,
      at: Date.now(),
      device_id,
      kind,
      severity,
      data,
      acknowledged_by: null,
      acknowledged_at: null,
    }
    this.events.unshift(e)
    this.publish({ type: 'event', data: e })
  }

  /** What the visitor does is written down as well. */
  note(action: string, target: string, detail: AuditEntry['detail'] = {}) {
    const id = this.audit.length + 1
    this.audit.unshift({ id, at: Date.now(), actor: this.user?.username ?? '', action, target, detail })
  }
}
