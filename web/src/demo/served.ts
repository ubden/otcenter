import type { Family, LibraryData, Model, VendorFile } from '../api/types'

const nothing = () => ({ tr: '', en: '' })

/** What a file leaves out about a model. */
const SILENT: Partial<Model> = {
  order_code: null,
  digital_inputs: null,
  digital_outputs: null,
  supply: null,
  chip: null,
  memory: null,
  radio: null,
  failsafe: false,
}

function model(m: Model): Model {
  return {
    ...SILENT,
    ...m,
    note: m.note ?? nothing(),
    size: { ...m.size, depth: m.size.depth ?? null },
    screen: m.screen
      ? { ...m.screen, px_width: m.screen.px_width ?? null, px_height: m.screen.px_height ?? null }
      : null,
    ports: (m.ports ?? []).map((p) => ({ ...p, label: p.label ?? '' })),
    io: m.io ?? [],
    pins: (m.pins ?? []).map((row) => ({
      ...row,
      pins: row.pins.map((p) => ({
        ...p,
        address: p.address ?? null,
        functions: p.functions ?? [],
        caution: p.caution ?? null,
        x: p.x ?? null,
        y: p.y ?? null,
      })),
    })),
  }
}

/** Families whose protocol has no driver yet are watched by checking their port. */
function reached(f: Family, drivers: Set<string>): Pick<Family, 'driver' | 'driver_options'> {
  if (!f.driver || drivers.has(f.driver)) return { driver: f.driver ?? null, driver_options: f.driver_options ?? {} }
  const port = f.driver === 'vnc' ? 5900 : (f.protocols.find((p) => p.port)?.port ?? 80)
  return { driver: 'tcp', driver_options: { port: String(port) } }
}

/** The library as the server hands it out: with everything that the files may leave out. See `library.rs`. */
export function asServed(vendors: VendorFile[], driverIds: string[]): LibraryData {
  const drivers = new Set(driverIds)
  const family = (f: Family): Family => ({
    ...f,
    ...reached(f, drivers),
    protocols: f.protocols.map((p) => ({ ...p, port: p.port ?? null, note: p.note ?? nothing() })),
    capabilities: f.capabilities.map((c) => ({
      ...c,
      requires_stop: c.requires_stop ?? null,
      note: c.note ?? nothing(),
    })),
    other_drivers: (f.other_drivers ?? [])
      .filter((o) => drivers.has(o.driver))
      .map((o) => ({ ...o, driver_options: o.driver_options ?? {} })),
    project_files: f.project_files ?? [],
    screen: f.screen
      ? {
          ...f.screen,
          port: f.screen.port ?? null,
          max_clients: f.screen.max_clients ?? null,
          setup: f.screen.setup ?? [],
          password: f.screen.password ?? nothing(),
          licence: f.screen.licence ?? nothing(),
        }
      : null,
    models: f.models.map(model),
  })
  return {
    vendors: vendors.map((v) => ({
      vendor: { ...v.vendor, former_names: v.vendor.former_names ?? [] },
      families: v.families.map(family),
    })),
  }
}
