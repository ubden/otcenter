import type { Bridge, Capability, DriverInfo, OptionSpec, Text, Version } from '../api/types'
import type { Base } from './recorded'

/** The same as in `api/tools`, which needs a browser. */
export const MAKER_PROGRAM = 'engineering-pc'

/** The controller whose program only the software of its maker can fetch. */
const HOST = '127.77.0.24'

/** The computer beside the line. Its owner has set up what may be started there. */
const computer = (now: number): Bridge => ({
  id: '01a2c71c7e8000000000000000000024',
  name: 'MUH-PC-01',
  created_at: now - 40 * 86_400_000,
  last_seen: now,
  host: 'DESKTOP-7F2K',
  version: '0.1.0',
  tools: [
    { name: 'Streç hattı okuma', purpose: 'read', minutes: 30 },
    { name: 'Streç hattı yükleme', purpose: 'write', minutes: 30 },
    { name: 'Projeyi L5X yap', purpose: 'export', minutes: 20 },
    { name: 'C diski imajı', purpose: 'image', minutes: 360 },
  ],
})

/** Adds that computer to the recorded plant, which was recorded without one. */
export function equip(base: Base): Base {
  const d = base.devices.find((x) => x.host === HOST)
  const bridge = computer(base.at)
  const [read, write] = bridge.tools.map((t) => t.name)
  if (!d) return base
  const program = {
    driver: MAKER_PROGRAM,
    options: { bridge: bridge.id, read, write },
    port: null,
    username: '',
    has_password: false,
  }
  const kept = (b: Base['backups'][number]) => ({
    ...b,
    device_version: b.project_version,
    device_version_at: b.project_version_at,
    project_version: null,
    project_version_at: null,
    verified_at: b.checked_at,
    tried_at: b.checked_at,
  })
  return {
    ...base,
    bridges: [...base.bridges, bridge],
    devices: base.devices.map((x) => (x === d ? ({ ...x, program } as typeof x) : x)),
    backups: base.backups.map((b) => (b.device_id === d.id ? kept(b) : b)),
  }
}

/** What that program has fetched came out of the device, not out of a folder. */
export function fetched(base: Base, device: string, versions: Version[]): Version[] {
  const way = base.devices.find((d) => d.id === device)?.program?.driver
  if (way === MAKER_PROGRAM)
    return versions.map((v) => ({ ...v, stream: 'device', reason: 'schedule', actor: '', restorable: true }))
  // Recorded before OTCenter could write these files back.
  return way === 'schneider-ftp' ? versions.map((v) => ({ ...v, restorable: true })) : versions
}

const both = (tr: string, en: string): Text => ({ tr, en })
const option = (key: string, label: Text, help = both('', '')): OptionSpec => ({
  key,
  label,
  help,
  default: '',
  ask: 'text',
  only_with: null,
  permits: null,
  in_run: null,
})
const able = (f: Capability['function'], note: Text): Capability => ({
  function: f,
  access: 'bridge',
  evidence: 'unverified',
  requires_stop: null,
  note,
})

/** What the server says about this way, which is newer than the recording. */
export const bridgeDriver: DriverInfo = {
  id: MAKER_PROGRAM,
  name: 'OTCenter Bridge',
  transport: 'tcp',
  default_port: 0,
  needs_credentials: false,
  options: [
    option('bridge', both('Mühendislik bilgisayarı', 'Engineering computer')),
    option('read', both('Cihazdan okuyan program', 'Program that reads the device')),
    option('write', both('Cihaza yükleyen program', 'Program that loads the device')),
    option(
      'extra',
      both('Ek bilgi', 'Extra value'),
      both(
        'Programın ayrıca istediği değer, örneğin yuva ya da istasyon numarası.',
        'What the program needs besides the address, such as a slot or a station number.',
      ),
    ),
    {
      ...option(
        'by_text',
        both('Yalnız okunabilir dosyaları karşılaştır', 'Compare only the readable files'),
        both(
          'Üretici yazılımı, program değişmese de proje dosyasını her seferinde farklı yazıyorsa açın. O zaman yalnız metin olarak okunabilen dosyalar değişince yeni sürüm saklanır.',
          "Turn it on when the maker's software writes its project file differently each time although nothing changed. Then a new version is kept only when a file that can be read as text has changed.",
        ),
      ),
      ask: 'switch',
      default: 'off',
    },
  ],
  capabilities: [
    able(
      'program_read',
      both(
        'Mühendislik bilgisayarında kurduğunuz program çalıştırılır; ne okuduğu ona bağlıdır.',
        'Starts the program you set up on the engineering computer; what it reads is up to it.',
      ),
    ),
    able(
      'program_write',
      both(
        'Mühendislik bilgisayarında kurduğunuz program çalıştırılır; yükleme biçimi ona bağlıdır.',
        'Starts the program you set up on the engineering computer; how it loads is up to it.',
      ),
    ),
  ],
}
