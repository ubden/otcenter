import type { Lang } from '../prefs'
import type { Family, Model, Vendor, VendorFile } from './types'

export interface Entry {
  vendor: Vendor
  family: Family
  model: Model
}

/** With its name in this language. Most names are types and read the same in both. */
export const named = <T extends { name: string; name_en?: string }>(x: T, lang: Lang): T =>
  lang === 'en' && x.name_en ? { ...x, name: x.name_en } : x

/** A maker and all its devices with their names in this language. */
export const inLanguage = (v: VendorFile, lang: Lang): VendorFile => ({
  vendor: named(v.vendor, lang),
  families: v.families.map((f) => ({ ...named(f, lang), models: f.models.map((m) => named(m, lang)) })),
})

/** Brand and model, except for the stand-ins, which have no brand. */
export const fullName = (e: Entry) => (e.vendor.id === 'generic' ? e.model.name : joined(e.vendor.name, e.model.name))

/** Both names, without saying twice what one ends and the other begins with: "Raspberry Pi 4". */
export function joined(vendor: string, model: string) {
  const [a, b] = [vendor.split(' '), model.split(' ')]
  const twice = a.findIndex((_, i) => a.slice(i).every((word, k) => word === b[k]))
  return (twice < 0 ? [...a, ...b] : [...a.slice(0, twice), ...b]).join(' ')
}

/** The family when it says more than the model name already does. */
export const familyName = (e: Entry) =>
  e.vendor.id === 'generic' || e.model.name.includes(e.family.name) ? '' : e.family.name
