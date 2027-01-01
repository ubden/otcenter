import { type Key, useI18n } from '../../../i18n'
import { type Connection, isRow } from '../../../technical/resolve'
import type { ConnectionKind } from '../../../technical/types'
import { usePortName } from '../facts'
import { rowName } from './rows'
import { firstSentence } from './sentence'

/** Kinds that no port of the library has, or that its short name does not explain. */
const OWN: Partial<Record<ConnectionKind, Key>> = {
  power: 'conn_power',
  io: 'conn_io',
  analog: 'conn_analog',
  relay: 'conn_relay',
  ground: 'conn_ground',
  video: 'conn_video',
  antenna: 'conn_antenna',
  battery: 'conn_battery',
  switch: 'conn_switch',
  other: 'conn_other',
  sd: 'conn_sd',
  micro_sd: 'conn_micro_sd',
  cf: 'conn_cf',
}

/** The name printed beside a connection, or the words for a row. */
export function useLabel() {
  const { t, locale } = useI18n()
  return (c: Pick<Connection, 'id' | 'label'>) => (isRow(c) ? rowName(c.label, t, locale) : c.label)
}

/** What kind of connection it is, in words. */
export function useKindName() {
  const { t, text } = useI18n()
  const portName = usePortName()
  return (c: Pick<Connection, 'is' | 'id' | 'label' | 'socket' | 'purpose'>) => {
    if (isRow(c)) return t('conn_pins')
    // Cards that only one maker has fit into no slot of the library.
    if (c.is === 'other' && ['sd', 'micro_sd', 'cf'].includes(c.socket)) return t('conn_card')
    if (c.is === 'switch' && c.socket === 'button') return t('conn_button')
    // Several connectors for modules stand side by side on some devices.
    if ((c.is === 'other' || (c.is === 'expansion' && !c.label)) && c.purpose) {
      const says = firstSentence(text(c.purpose))
      if (says.length <= 60) return says
    }
    return OWN[c.is] ? t(OWN[c.is]!) : portName(c.is)
  }
}

/** The name printed beside it, and what it is. */
export function useConnectionName() {
  const kindOf = useKindName()
  const labelOf = useLabel()
  return (c: Connection) => {
    const kind = kindOf(c)
    const label = labelOf(c)
    return label && label !== kind ? `${label} · ${kind}` : kind
  }
}
