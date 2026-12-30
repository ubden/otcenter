import type { DriverInfo, Family, Model, VendorFile } from '../api/types'

const files = import.meta.glob<VendorFile>('../../../library/*.json', { import: 'default' })

const SILENT = { tr: '', en: '' }

/** What a file leaves out, as `library.rs` reads it. */
const filled = <T extends object>(missing: Partial<T>, given: T): T => ({ ...missing, ...given })
const wholeModel = (m: Model) => ({
  ...filled<Model>(
    {
      order_code: null,
      digital_inputs: null,
      digital_outputs: null,
      supply: null,
      chip: null,
      memory: null,
      radio: null,
      io: [],
      failsafe: false,
      note: SILENT,
    },
    m,
  ),
  size: filled({ depth: null }, m.size),
  screen: m.screen ? filled({ px_width: null, px_height: null }, m.screen) : null,
  ports: (m.ports ?? []).map((p) => filled({ label: '' }, p)),
  pins: (m.pins ?? []).map((row) => ({
    ...row,
    pins: row.pins.map((p) => filled({ address: null, functions: [], caution: null, x: null, y: null }, p)),
  })),
  drawing: filled({ params: {} }, m.drawing),
})
const wholeFamily = (f: Family) => ({
  ...filled<Family>({ driver: null, driver_options: {}, project_files: [], sources: [] }, f),
  protocols: f.protocols.map((p) => filled({ port: null, note: SILENT }, p)),
  other_drivers: (f.other_drivers ?? []).map((o) => filled({ driver_options: {} }, o)),
  capabilities: f.capabilities.map((c) => filled({ requires_stop: null, note: SILENT }, c)),
  screen: f.screen
    ? filled({ port: null, max_clients: null, setup: [], password: SILENT, licence: SILENT, note: SILENT }, f.screen)
    : null,
  models: f.models.map(wholeModel),
})

/** A maker may be split over several files; the stand-ins come last. */
export function joined(parts: VendorFile[]): VendorFile[] {
  const vendors = new Map<string, VendorFile>()
  for (const part of parts) {
    const families = part.families.map(wholeFamily)
    const known = vendors.get(part.vendor.id)
    if (known) known.families.push(...families)
    else vendors.set(part.vendor.id, { vendor: filled({ former_names: [] }, part.vendor), families })
  }
  const last = (v: VendorFile) => Number(v.vendor.id === 'generic')
  return [...vendors.values()].sort(
    (a, b) => last(a) - last(b) || a.vendor.name.localeCompare(b.vendor.name, 'en', { sensitivity: 'base' }),
  )
}

const read = new Map<string, Promise<VendorFile>>()
function readFile(name: string) {
  let file = read.get(name)
  if (!file) {
    file = files[name]!()
    read.set(name, file)
    // The next one who asks tries again.
    file.catch(() => read.delete(name))
  }
  return file
}
const names = Object.keys(files).sort()

let loaded: Promise<VendorFile[]> | undefined
/** The device library without a server, put together as `library.rs` does it. */
export function loadLibrary(): Promise<VendorFile[]> {
  if (!loaded) {
    loaded = Promise.all(names.map(readFile)).then(joined)
    loaded.catch(() => {
      loaded = undefined
    })
  }
  return loaded
}

/** One maker only, for whoever needs no more. */
export async function loadMaker(id: string): Promise<VendorFile | undefined> {
  const own = names.filter((name) => {
    const file = name.slice(name.lastIndexOf('/') + 1, -'.json'.length)
    return file === id || file === `${id}-plc` || file === `${id}-hmi`
  })
  return joined(await Promise.all(own.map(readFile)))[0]
}

/** What the drivers of the program say about themselves, without the options of their connections. */
export type Driver = Pick<DriverInfo, 'id' | 'name' | 'capabilities'>
export const loadDrivers = () => import('./data/drivers.json').then((m) => m.default as Driver[])
