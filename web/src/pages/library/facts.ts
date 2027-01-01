import { type Entry, useDrivers } from '../../api/queries'
import type { Capability, Model } from '../../api/types'
import { isProgram } from '../../drawings'
import { type Key, useI18n } from '../../i18n'
import { handsOut } from '../device/data/state'
import { readsProgram } from '../devices/connection'

const PORT: Record<string, string> = {
  ethernet: 'Ethernet',
  fiber: 'Fiber',
  rs232: 'RS-232',
  rs485: 'RS-485',
  rs422: 'RS-422',
  usb_a: 'USB-A',
  usb_b: 'USB-B',
  usb_mini: 'USB mini',
  usb_micro: 'USB micro',
  usb_c: 'USB-C',
  sd: 'SD',
  micro_sd: 'microSD',
  cf: 'CF',
  can: 'CAN',
  profibus: 'PROFIBUS',
  mpi: 'MPI',
  hdmi: 'HDMI',
}

/** The sockets of a model by kind, however they are spread over the front. */
export function portsOf(ports: Model['ports']) {
  const out = new Map<string, number>()
  for (const p of ports) out.set(p.kind, (out.get(p.kind) ?? 0) + p.count)
  return out
}

export function usePortName() {
  const { t } = useI18n()
  return (kind: string) =>
    PORT[kind] ?? (kind === 'audio' ? t('port_audio') : kind === 'expansion' ? t('port_expansion') : kind)
}

/** The sockets with the names printed beside them, for somebody who stands in front of the device. */
export function usePortNames() {
  const portName = usePortName()
  return (ports: Model['ports']) =>
    ports
      .map((p) => {
        const kind = (p.count > 1 ? `${p.count} × ` : '') + portName(p.kind)
        return p.label && p.label !== portName(p.kind) ? `${kind} (${p.label})` : kind
      })
      .join(', ')
}

/** Runs a safety program, which people rely on with their lives. The server refuses to write to it. */
export const isFailsafe = ({ family, model }: Pick<Entry, 'family' | 'model'>) =>
  model.failsafe || family.class === 'safety_plc'

export const FACTS = [
  'id_order_code',
  'dims',
  'screen',
  'io',
  'ports',
  'supply',
  'software',
  'languages',
  'protocols',
] as const satisfies Key[]
export type Fact = (typeof FACTS)[number]

/** What the library knows about a model, in words. Empty where it knows nothing. */
export function useFacts() {
  const { t, locale } = useI18n()
  const portName = usePortName()
  const number = (v: number) => v.toLocaleString(locale)
  return ({ family: f, model: m }: Entry): Record<Fact, string> => {
    const { width, height, depth, confirmed } = m.size
    const size = [width, height, ...(depth ? [depth] : [])].map(number).join(' × ')
    return {
      id_order_code: m.order_code ?? '',
      dims: isProgram(m) ? '' : `${size} mm${confirmed ? '' : ` (${t('dims_guess')})`}`,
      screen: m.screen
        ? `${number(m.screen.inches)}″${m.screen.px_width ? `, ${m.screen.px_width} × ${m.screen.px_height}` : ''}`
        : '',
      io:
        m.digital_inputs != null || m.digital_outputs != null
          ? `${m.digital_inputs ?? '–'} / ${m.digital_outputs ?? '–'}`
          : '',
      ports: [...portsOf(m.ports)].map(([kind, n]) => (n > 1 ? `${n} × ` : '') + portName(kind)).join(', '),
      supply: m.supply ?? '',
      software: f.tools.join(', '),
      languages: f.languages.join(', '),
      protocols: f.protocols.map((p) => (p.port ? `${p.name} (${p.port})` : p.name)).join(', '),
    }
  }
}

/**
 * `ready`: OTCenter does it by itself today. `guided`: a person does it with the software of
 * the vendor. `known`: there is a way, but OTCenter does not have it yet. `refused`: OTCenter
 * does not do it on purpose.
 */
export type AbilityState = 'ready' | 'guided' | 'known' | 'none' | 'refused'

interface Ability {
  /** Recipes and logs of a panel are no program, so the library lists them apart. */
  function: Capability['function'] | 'data'
  state: AbilityState
  /** How sure this is, in words. */
  proof: string
  /** What little a driver does that only knocks on the door. */
  limit?: string
  notes: string[]
}

const ORDER: Capability['function'][] = [
  'health',
  'identify',
  'fingerprint',
  'program_read',
  'program_write',
  'restore',
  'image',
  'screen',
]

/**
 * What OTCenter can do with a model. The library says what the vendor documents, the driver
 * says what our own code really does and where it was tried; neither may speak for the other.
 */
export function useAbilities() {
  const { t, text, locale } = useI18n()
  const drivers = useDrivers().data ?? []
  return ({ family: f, model }: Entry): Ability[] => {
    const driver = drivers.find((d) => d.id === f.driver)
    // These two only knock on the door.
    const reachOnly = driver?.id === 'tcp' || driver?.id === 'ping'
    const helpers = new Set(f.other_drivers.map((o) => o.driver))
    const files = handsOut(f, model)
    const data: Ability[] = files
      ? [
          {
            function: 'data',
            state: 'ready',
            proof: `${t('e_documented')}, ${t('e_simulated').toLocaleLowerCase(locale)}`,
            notes: [t('f_data_p')],
          },
        ]
      : []
    const own = ORDER.flatMap((name) => {
      const said = f.capabilities.find((c) => c.function === name)
      const own = driver?.capabilities.find((c) => c.function === name)
      // The program can come over a second connection beside the usual one.
      const isProgram = name === 'program_read' || name === 'restore'
      const helper = own || !isProgram ? undefined : drivers.find((d) => helpers.has(d.id) && readsProgram(d))
      const does = own ?? helper?.capabilities.find((c) => c.function === name)
      const row = (state: AbilityState, proof: string, ...notes: string[]): Ability[] => [
        { function: name, state, proof, notes: notes.filter(Boolean) },
      ]
      const note = text(said?.note)
      if (name === 'restore') {
        // The makers' documents say nothing about this one; the driver does, for whatever can be read whole.
        const isRead = f.capabilities.some(
          (c) => (c.function === 'program_read' || c.function === 'image') && c.access === 'automatic',
        )
        if (!does || !isRead || isFailsafe({ family: f, model })) return []
        const over = helper ? `${t('program_way')}: ${helper.name}` : ''
        return row(
          'ready',
          t(`e_${does.evidence}`) + (does.requires_stop ? ` · ${t('needs_stop')}` : ''),
          over,
          text(does.note),
        )
      }
      if (name === 'program_write' && isFailsafe({ family: f, model })) return row('refused', '', t('failsafe_p'))
      if (does && (reachOnly || (name === 'health' && said?.access !== 'automatic'))) {
        const more = note && said?.access !== 'none'
        const limit = reachOnly ? text(does.note) : undefined
        return row('ready', t(`e_${does.evidence}`), text(does.note), more ? `${t('ab_known')}: ${note}` : '').map(
          (a) => ({ ...a, limit }),
        )
      }
      if (does && said?.access === 'automatic') {
        const first = t(said.evidence === 'documented' ? 'e_documented' : 'e_model_unverified')
        const over = helper ? `${t('program_way')}: ${helper.name}` : ''
        return row(
          'ready',
          `${first}, ${t(`e_${does.evidence}`).toLocaleLowerCase(locale)}`,
          note,
          over,
          text(does.note),
        )
      }
      if (!said) return []
      if (said.access === 'none') return row('none', '', note)
      const proof = t(`e_${said.evidence}`) + (said.requires_stop ? ` · ${t('needs_stop')}` : '')
      if (said.access === 'assisted') return row('guided', proof, note)
      // OTCenter shows panels over VNC and their own web pages without a driver.
      const shows = name === 'screen' && (f.screen?.method === 'vnc' || f.screen?.method === 'web')
      return row(shows ? 'ready' : 'known', proof, note)
    })
    return [...own, ...data]
  }
}
