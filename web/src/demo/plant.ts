import type { DemoAction, Device, DeviceStatus } from '../api/types'
import type { HealthReport } from '../api/types/HealthReport'
import { guest } from './guest'
import { noted, type Outcome } from './monitor'
import { type Health, type Unit, units } from './recorded'
import { demoOnly, missing, Refusal } from './refusal'
import { answerTime } from './samples'
import type { World } from './world'

/** How a simulator of the plant stands now. */
export interface Site {
  unit: Unit
  look: number
  isAway: boolean
  isProtected: boolean
}

const MOVES: DemoAction[] = ['run', 'stop', 'fault', 'clear']
/** Milliseconds between two entries of the recorded values. */
const PACE = 5000

/** The devices behind the network: what they answer, and what the buttons of the virtual plant do to them. */
export class Plant {
  private readonly sites = new Map<string, Site>()
  private readonly due = new Map<string, number>()
  /** Simulators whose buttons the visitor has pressed. Nothing else happens to them any more. */
  readonly touched = new Set<string>()
  /** Somebody has pressed the button. The program of the device is another one from now on. */
  onEdit: (d: Device, unit: Unit) => void = () => {}
  onRecipe: (d: Device) => void = () => {}
  onScreen: (d: Device, isOn: boolean) => void = () => {}

  constructor(private readonly world: World) {}

  site(id: string): Site | undefined {
    if (!this.isOurs(id)) return undefined
    return [...this.sites.values()].find((s) => s.unit.ids.includes(id))
  }
  isAway(id: string) {
    return !!this.site(id)?.isAway
  }

  /** Whether the virtual plant answers for the device. The others were added by the visitor or sent to another address. */
  isOurs(id: string) {
    const host = this.world.devices.find((d) => d.id === id)?.host
    return this.world.base.devices.some((d) => d.id === id && d.host === host)
  }

  async act(host: string, action: DemoAction) {
    const all = await units()
    const known = this.world.base.demo.find((d) => d.host === host)
    if (!known) throw missing('demo')
    if (!known.actions.includes(action)) throw new Refusal(422, 'invalid_action')
    // These two are for the next program that is loaded, and the demo loads none.
    if (action === 'refuse_load' || action === 'fall_back') throw demoOnly()
    const unit = all[host]!
    let site = this.sites.get(host)
    if (!site) {
      site = { unit, look: unit.start, isAway: false, isProtected: false }
      this.sites.set(host, site)
    }
    if (MOVES.includes(action)) site.look = unit.looks[site.look]?.to[action] ?? site.look
    if (action === 'disconnect' || action === 'connect') this.connect(site, action === 'connect')
    if (action === 'protect' || action === 'unprotect') site.isProtected = action === 'protect'
    const d = this.world.devices.find((x) => unit.ids.includes(x.id))
    if (!d) return
    if (action === 'edit_program') this.onEdit(d, unit)
    if (action === 'edit_recipe') this.onRecipe(d)
    if (action === 'screen_off' || action === 'screen_on') this.onScreen(d, action === 'screen_on')
  }

  private connect(site: Site, isOn: boolean) {
    const changes = site.isAway === isOn
    site.isAway = !isOn
    const { way, ways } = site.unit
    if (!changes || !way || !ways) return
    // One alarm for the broker instead of one for every device behind it.
    if (!isOn) {
      this.world.ways = ways
      this.lostAt = Date.now()
      return this.world.event(null, 'way.lost', 'fault', way as never)
    }
    this.world.ways = []
    const { way: name } = way as { way: string }
    this.world.event(null, 'way.back', 'info', { way: name, after_ms: Date.now() - this.lostAt })
  }
  private lostAt = 0

  /** Asks a device how it is, as the server does every few seconds. */
  check(id: string): DeviceStatus {
    const d = this.world.device(id)
    if (!d.host || !d.driver) throw new Refusal(409, 'not_monitored')
    this.due.set(id, Date.now() + d.poll_seconds * 1000)
    return noted(this.world, id, this.ask(d))
  }

  private ask(d: Device): Outcome {
    const latency = answerTime(d.id, Date.now())
    if (!this.isOurs(d.id)) {
      const { health, like } = guest(this.world, d)
      return { health: this.moving(health, like), latency, identity: null }
    }
    const recorded = this.world.base.status.find((s) => s.device_id === d.id)!
    const { identity } = recorded
    const site = this.site(d.id)
    if (!site) return { health: this.moving(recorded, d.id), latency, identity }
    const place = site.unit.ids.indexOf(d.id)
    if (site.isAway) return { health: site.unit.away![place]!, latency: null, identity, isWayLost: !!site.unit.way }
    return { health: this.moving(site.unit.looks[site.look]!.states[place]!, d.id), latency, identity }
  }

  /** The recorded minute goes round, so that the values move. */
  private moving(health: Health, like: string): Health {
    const { series, status } = this.world.base
    const row = series[like]?.[Math.floor(Date.now() / PACE) % (series[like].length || 1)]
    const columns = status.find((s) => s.device_id === like)?.metrics.map((m) => m.id) ?? []
    const elapsed = (Date.now() - this.world.since) / 1000
    const metrics = health.metrics.map((m) => {
      if (m.id === 'uptime') return { ...m, value: Math.round(m.value + elapsed) }
      return { ...m, value: row?.[columns.indexOf(m.id) + 1] ?? m.value }
    })
    const { condition, mode, error_kind, error_text, diagnostics } = health
    return { condition, mode, error_kind, error_text, diagnostics, metrics }
  }

  /** Tries a connection before it is saved. */
  test(d: Device) {
    const { health, latency, identity } = this.ask(d)
    if (latency === null) throw new Refusal(502, 'device_timeout', health.error_text ?? '')
    const { condition, mode, diagnostics, metrics } = health
    const report: HealthReport = {
      contact: 'device',
      lost: null,
      unsure: false,
      unjudged: [],
      condition,
      mode,
      diagnostics,
      metrics,
    }
    return { latency_ms: latency, health: report, identity }
  }

  /** Goes round among the devices. Call it often; it asks only those whose time has come. */
  tick() {
    for (const { id, driver, host, poll_seconds } of this.world.devices) {
      if (!driver || !host) continue
      const due = this.due.get(id)
      // Not all in the same moment.
      if (due === undefined) this.due.set(id, Date.now() + Math.random() * poll_seconds * 1000)
      else if (due <= Date.now()) this.check(id)
    }
  }

  forget(id: string) {
    this.due.delete(id)
    this.world.status.delete(id)
    this.world.backups.delete(id)
  }
}
