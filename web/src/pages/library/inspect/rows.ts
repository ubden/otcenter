import type { Key } from '../../../i18n'
import { en } from '../../../i18n/en'

/** Rows of contacts that have no name on the device, only a plain word in the library. */
const ROWS: Record<string, Key> = {
  left: 'row_left',
  right: 'row_right',
  top: 'row_top',
  bottom: 'row_bottom',
  terminals: 'row_terminals',
  terminal: 'row_terminals',
  supply: 'row_supply',
  power: 'row_supply',
  relays: 'row_relays',
  load: 'row_load',
  inputs: 'row_inputs',
  input: 'row_inputs',
  outputs: 'row_outputs',
  output: 'row_outputs',
}

/** The longer words first, because they have shorter ones in them. */
const WORDS = (Object.keys(en) as Key[])
  .filter((k) => k.startsWith('rw_'))
  .map((key) => ({
    key,
    says: new RegExp(`(?<!\\w)${en[key].replace('.', '\\.').replace('{n}', '(\\d+)')}(?!\\w)`, 'gi'),
  }))
  .sort((a, b) => en[b.key].length - en[a.key].length)

/** A row in plain words. Names in capitals and numbers, such as `POWER` and `X01-X08`, are printed on the device. */
export function rowName(label: string, t: (key: Key, values?: { n: string }) => string, locale: string): string {
  const whole = ROWS[label]
  if (whole) return t(whole)
  const found: string[] = []
  let name = label
  // What is found is kept aside, so that no word is looked up in a translation.
  for (const { key, says } of WORDS)
    name = name.replace(says, (word, n) => {
      if (word === word.toUpperCase()) return word
      found.push(t(key, { n: String(n) }))
      return `\0${found.length - 1}\0`
    })
  name = name.replace(/\0(\d+)\0/g, (_, i) => found[Number(i)]!)
  return name === label && !found.length ? label : name[0]!.toLocaleUpperCase(locale) + name.slice(1)
}
