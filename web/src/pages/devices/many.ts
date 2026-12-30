import type { Entry } from '../../api/queries'
import type { Announced, Claim, DeviceInput } from '../../api/types'
import { plain } from '../library/search'
import { type Options, settingsFor } from './connection'

/** A device that was found at a broker, on its way into the list of the plant. */
export interface Draft {
  key: string
  claim: Claim
  /** Null while OTCenter cannot read it. */
  settings: Partial<DeviceInput> | null
  /** The device that reads it already. */
  addedAs: string | null
  /** Saved a moment ago, but not all of it. The next try goes on from there. */
  madeAs?: string
  name: string
  modelId: string
  on: boolean
  error?: unknown
}

/** The model that a claim names, if the library knows exactly one that this driver reads. */
export function modelOf(c: Claim, driver: string | null | undefined, entries: Entry[]): Entry | undefined {
  // An installation names the kind of its radio, but it is always the same program.
  if (driver === 'zigbee2mqtt') return entries.find((e) => e.family.driver === driver)
  const said = plain(c.model)
  if (said.length < 3) return undefined
  const found = entries.filter(
    ({ vendor, family, model }) =>
      [family, ...family.other_drivers].some((way) => way.driver === driver) &&
      [model.order_code, model.name, vendor.name + model.name].some((name) => plain(name) === said),
  )
  const byMaker = found.filter((e) => plain(e.vendor.name) === plain(c.maker))
  const best = byMaker.length ? byMaker : found
  return best.length === 1 ? best[0] : undefined
}

/** What can be added stands first. Only what is recognised is chosen from the start. */
export function draftsOf(boards: Announced[], way: Options, entries: Entry[]): Draft[] {
  const drafts = boards.map(({ claim, device_id }): Draft => {
    const settings = settingsFor(claim, way)
    const model = settings ? modelOf(claim, settings.driver, entries) : undefined
    return {
      key: `${claim.kind} ${claim.id}`,
      claim,
      settings,
      addedAs: device_id,
      name: claim.name || claim.id,
      modelId: model?.model.id ?? '',
      on: !!model && !device_id,
    }
  })
  return [...drafts.filter(isOpen), ...drafts.filter((d) => !isOpen(d))]
}

export const isOpen = (d: Draft) => !!d.settings && !d.addedAs

/** A chosen model also serves the devices of the same kind that have none yet. */
export function withModel(drafts: Draft[], key: string, modelId: string): Draft[] {
  const chosen = drafts.find((d) => d.key === key)
  const isTwin = (d: Draft) =>
    isOpen(d) &&
    !d.modelId &&
    !!d.claim.model &&
    d.claim.model === chosen?.claim.model &&
    d.claim.maker === chosen.claim.maker
  return drafts.map((d) => (d.key === key || isTwin(d) ? { ...d, modelId, on: true } : d))
}
