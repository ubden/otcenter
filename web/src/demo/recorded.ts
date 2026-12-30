import type {
  AppState,
  Area,
  AuditEntry,
  BackupPolicy,
  BackupState,
  Bridge,
  CardImage,
  ComparedFile,
  Copied,
  CopyTarget,
  DataContent,
  DataFile,
  DataKind,
  DemoAction,
  DemoDevice,
  Device,
  DeviceData,
  DeviceScreen,
  DeviceStatus,
  DriverInfo,
  ErrorKind,
  Event,
  IoPoint,
  IoSource,
  Job,
  LibraryData,
  Placement,
  RunningProgram,
  ScreenCheck,
  ScreenPolicy,
  Severity,
  TextView,
  Version,
  VersionFile,
  VersionText,
  Watch,
} from '../api/types'
import { mover } from './time'

/** What the first page asks for. The keys are the addresses. */
export interface Base {
  at: number
  /** Devices with a history, and the file that holds it. */
  programs: Record<string, string>
  /** One minute of answer times and measured values. */
  series: Record<string, (number | null)[][]>
  state: AppState
  areas: Area[]
  devices: Device[]
  placements: Placement[]
  status: DeviceStatus[]
  ways: string[]
  backups: BackupState[]
  'backups/policy': BackupPolicy
  jobs: Job[]
  demo: DemoDevice[]
  bridges: Bridge[]
  watches: Watch[]
  copies: CopyTarget[]
  update: unknown
  'screens/policy': ScreenPolicy
  events: Event[]
}

export interface Rest {
  drivers: DriverInfo[]
  audit: AuditEntry[]
  users: { id: string; username: string; name: string }[]
  looks: Record<string, unknown>
  of: Record<
    string,
    {
      screen: DeviceScreen
      data: DeviceData
      running: RunningProgram | null
      copies: Copied[]
      images: { images: CardImage[]; usual: string | null }
    }
  >
  [path: string]: unknown
}

export type Pins =
  | { error: { status: number; code: string; detail: string } }
  | { source: IoSource; points: Omit<IoPoint, 'value'>[]; frames: (number | null)[][] }

/** What a device says about itself in one state. */
export type Health = Pick<DeviceStatus, 'condition' | 'mode' | 'error_kind' | 'error_text' | 'diagnostics' | 'metrics'>

/** A simulator of the virtual plant: the states it can be in, and which button leads where. */
export interface Unit {
  ids: string[]
  start: number
  looks: { states: Health[]; to: Partial<Record<DemoAction, number>> }[]
  /** Without a network. */
  away?: Health[]
  /** What is told when a broker is gone that others are heard through. */
  way?: unknown
  ways?: string[]
  /** What is told of another program where nobody can read it. */
  edited?: { kind: string; severity: Severity; data: unknown }
}
export type Units = Record<string, Unit> & {
  protected: { error_kind: ErrorKind; error_text: string }
  screen: { off: ScreenCheck; on: ScreenCheck }
}

/** The history of a device, and changes that wait for somebody to press the button. */
export interface Program {
  versions: Version[]
  stock: Version[]
  details: Record<string, { files: VersionFile[]; texts: (VersionText & { part: number })[] }>
  /** A plain text, or a view that is more than its lines. */
  parts: (string | TextView)[]
  /** By `newer/older`. */
  compared: Record<string, ComparedFile[]>
  texts: Record<string, number>
}

export interface Recipes {
  files: Record<DataKind, DataFile[]>
  details: Record<string, DataContent[]>
  stock: { file: string; content: DataContent }[]
  texts: Record<string, TextView>
  pairs: Record<string, TextView>
}

const files = import.meta.glob<unknown>('./recorded/**/*.json', { import: 'default' })

/** When this page was opened. For the visitor the recording ended then. */
const now = Date.now()
let move: ReturnType<typeof mover> | undefined

async function load<T>(name: string): Promise<T> {
  const file = files[`./recorded/${name}.json`]
  if (!file) throw new Error(`nothing recorded: ${name}`)
  const value = (await file()) as T
  if (!move) move = mover(name === 'base' ? (value as Base).at : (await base()).at, now)
  return move(value)
}

const kept = new Map<string, Promise<unknown>>()
/** Everything is fetched once, when somebody asks for it first. What did not come is asked for again. */
function once<T>(name: string): Promise<T> {
  let value = kept.get(name)
  if (!value) {
    value = load<T>(name)
    value.catch(() => kept.delete(name))
    kept.set(name, value)
  }
  return value as Promise<T>
}

export const base = () => once<Base>('base')
export const rest = () => once<Rest>('rest')
export const pins = () => once<{ pace: number; of: Record<string, Pins> }>('io')
export const units = () => once<Units>('units')
export const recipes = () => once<Recipes>('recipes')
export const program = (file: string) => once<Program>(`programs/${file}`)
/** Only the devices of the virtual plant. */
export const fewDevices = () => once<LibraryData>('library')
