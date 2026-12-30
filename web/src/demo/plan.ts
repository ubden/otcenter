import type { Area, AreaInput, Device, DeviceInput, Placement, PlanSize } from '../api/types'
import type { Plant } from './plant'
import { invalid, missing, Refusal } from './refusal'
import { newId, type World } from './world'

const MOST_NAME = 120

/** Areas, devices and where they stand. Checked like the server checks them. */
export class Plan {
  constructor(
    private readonly world: World,
    private readonly plant: Plant,
  ) {}

  private changed() {
    this.world.publish({ type: 'inventory' })
  }

  area(id: string): Area {
    const a = this.world.areas.find((x) => x.id === id)
    if (!a) throw missing('area')
    return a
  }

  private name(text: unknown) {
    const name = String(text ?? '').trim()
    if (!name || name.length > MOST_NAME) throw invalid('name')
    return name
  }

  /** An area and everything above it. */
  private lineage(id: string | null): string[] {
    const a = this.world.areas.find((x) => x.id === id)
    return a ? [a.id, ...this.lineage(a.parent_id)] : []
  }

  createArea({ parent_id, name }: AreaInput): Area {
    if (parent_id) this.area(parent_id)
    const beside = this.world.areas.filter((a) => a.parent_id === parent_id)
    const area: Area = {
      id: newId(),
      parent_id: parent_id ?? null,
      name: this.name(name),
      position: Math.max(0, ...beside.map((a) => a.position)) + 1,
      plan_image: null,
      plan_width: null,
      plan_height: null,
    }
    this.world.areas.push(area)
    this.world.note('area.create', area.name)
    this.changed()
    return area
  }

  renameArea(id: string, text: string): Area {
    const area = this.area(id)
    const from = area.name
    area.name = this.name(text)
    this.world.note('area.rename', area.name, { from })
    this.changed()
    return area
  }

  removeArea(id: string) {
    const { name } = this.area(id)
    const { areas, devices } = this.world
    if (areas.some((a) => a.parent_id === id) || devices.some((d) => d.area_id === id))
      throw new Refusal(409, 'area_not_empty')
    this.world.areas = areas.filter((a) => a.id !== id)
    this.world.placements = this.world.placements.filter((p) => p.area_id !== id)
    this.world.note('area.delete', name)
    this.changed()
  }

  async setPlan(id: string, { width, height }: PlanSize, image: Blob): Promise<Area> {
    const area = this.area(id)
    if (!/^image\/(png|jpeg|webp)$/.test(image.type)) throw invalid('image')
    const hash = newId() + newId()
    this.world.plans.set(hash, image)
    Object.assign(area, { plan_image: hash, plan_width: width, plan_height: height })
    this.world.note('area.plan', area.name, { sha256: hash })
    this.changed()
    return area
  }

  resizePlan(id: string, { width, height }: PlanSize): Area {
    const area = this.area(id)
    if (!area.plan_image) throw missing('plan')
    Object.assign(area, { plan_width: width, plan_height: height })
    this.changed()
    return area
  }

  removePlan(id: string): Area {
    const area = this.area(id)
    Object.assign(area, { plan_image: null, plan_width: null, plan_height: null })
    this.world.note('area.plan_remove', area.name)
    this.changed()
    return area
  }

  private checked(input: DeviceInput): DeviceInput {
    this.area(input.area_id)
    return { ...input, name: this.name(input.name), asset_tag: input.asset_tag.trim(), host: input.host.trim() }
  }

  createDevice(input: DeviceInput): Device {
    const now = Date.now()
    const { program, ...rest } = this.checked(input)
    const d: Device = {
      ...rest,
      id: newId(),
      has_password: false,
      created_at: now,
      updated_at: now,
      program: program && { ...program, has_password: false },
    }
    this.world.devices.push(d)
    this.world.backups.set(d.id, this.noBackup(d.id))
    this.world.note('device.create', d.name, { id: d.id, model: d.model_id, host: d.host })
    this.changed()
    this.soon(d)
    return d
  }

  /** The first answer of a device should not keep the visitor waiting. */
  private soon({ id, driver, host }: Device) {
    if (!driver || !host) return
    setTimeout(() => {
      if (this.world.devices.some((d) => d.id === id)) this.plant.check(id)
    }, 700)
  }

  private noBackup(device_id: string) {
    return {
      device_id,
      automatic: true,
      checked_at: null,
      verified_at: null,
      tried_at: null,
      failures: 0,
      error_kind: null,
      error_text: null,
      device_version: null,
      device_version_at: null,
      project_version: null,
      project_version_at: null,
      watches: 0,
      changed_at: null,
      change_is_sure: false,
      is_watched: false,
    }
  }

  updateDevice(id: string, input: DeviceInput): Device {
    const d = this.world.device(id)
    const old = { ...d }
    const { program, ...rest } = this.checked(input)
    Object.assign(d, rest, {
      updated_at: Date.now(),
      program: program && { ...program, has_password: d.program?.has_password ?? false },
    })
    const lineage = this.lineage(d.area_id)
    // After a move the device leaves the drawings of areas it no longer belongs to.
    this.world.placements = this.world.placements.filter((p) => p.device_id !== id || lineage.includes(p.area_id))
    this.world.note('device.update', d.name, {
      id,
      host: [old.host, d.host],
      driver: [old.driver, d.driver],
      name: [old.name, d.name],
    })
    if (!d.driver || !d.host) this.world.status.delete(id)
    this.changed()
    this.soon(d)
    return d
  }

  removeDevice(id: string) {
    const d = this.world.device(id)
    this.world.devices = this.world.devices.filter((x) => x !== d)
    this.world.placements = this.world.placements.filter((p) => p.device_id !== id)
    this.world.jobs = this.world.jobs.filter((j) => j.device_id !== id)
    this.plant.forget(id)
    this.world.note('device.delete', d.name, { id, model: d.model_id, host: d.host })
    this.changed()
  }

  place(list: Placement[]) {
    for (const p of list) {
      const others = this.world.placements.filter((x) => x.area_id !== p.area_id || x.device_id !== p.device_id)
      if (p.x === null || p.y === null) {
        this.world.placements = others
        continue
      }
      if (!Number.isFinite(p.x) || !Number.isFinite(p.y)) throw invalid('position')
      if (!this.lineage(this.world.device(p.device_id).area_id).includes(p.area_id)) throw invalid('placement')
      this.world.placements = [...others, p]
    }
    this.changed()
  }
}
