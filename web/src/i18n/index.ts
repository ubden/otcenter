import { ApiError } from '../api/client'
import type { Event, Text } from '../api/types'
import { changeOf, shownPath } from '../pages/device/data/names'
import { type Lang, usePrefs } from '../prefs'
import { en } from './en'
import { fill, type Values } from './fill'
import { type Key, tr } from './tr'

export type { Key } from './tr'

/** More findings than this in one event would push everything else off the screen. */
const LISTED = 4

const UNITS = ['second', 'minute', 'hour', 'day'] as const

function speak(lang: Lang) {
  const words = lang === 'tr' ? tr : en
  const locale = lang === 'tr' ? 'tr-TR' : 'en-GB'
  const relative = new Intl.RelativeTimeFormat(locale, { numeric: 'auto', style: 'short' })
  const moment = new Intl.DateTimeFormat(locale, { dateStyle: 'short', timeStyle: 'medium' })
  const lengths = new Map(
    UNITS.map((unit) => [unit, new Intl.NumberFormat(locale, { style: 'unit', unit, unitDisplay: 'long' })]),
  )
  const t = (key: Key, values?: Values) => (values ? fill(words[key], values) : words[key])
  const has = (key: string): key is Key => key in words

  const unit = (ms: number): [number, (typeof UNITS)[number]] => {
    const s = Math.abs(ms) / 1000
    if (s < 60) return [Math.round(s), 'second']
    if (s < 3600) return [Math.round(s / 60), 'minute']
    if (s < 86_400) return [Math.round(s / 3600), 'hour']
    return [Math.round(s / 86_400), 'day']
  }
  const ago = (at: number, now = Date.now()) => {
    const [value, name] = unit(now - at)
    return relative.format(-value, name)
  }
  const duration = (ms: number) => {
    const [value, name] = unit(ms)
    return lengths.get(name)!.format(value)
  }
  const when = (at: number) => moment.format(at)
  const text = (x: Text | null | undefined) => x?.[lang] || x?.en || x?.tr || ''
  const error = (e: unknown) => {
    if (!(e instanceof ApiError)) return String(e)
    const key = `err_${e.code}`
    return has(key) ? t(key, { detail: e.detail }) : e.message
  }
  const event = (e: Event) => {
    const d = (e.data ?? {}) as Record<string, unknown>
    const mode = (m: unknown) => (has(`m_${m}`) ? t(`m_${m}` as Key) : String(m))
    const told = ((d.findings ?? []) as { text: Text; code: string }[]).map((f) => text(f.text) || f.code)
    const more = told.splice(LISTED).length
    const values: Values = {
      t: typeof d.after_ms === 'number' ? duration(d.after_ms) : '',
      // Whole sentences stand after each other; names are listed.
      list: told.join(told.some((s) => /[.!?]$/.test(s)) ? ' ' : ', ') + (more ? ` (+${more})` : ''),
      from: e.kind === 'device.mode' ? mode(d.from) : String(d.from ?? ''),
      to: e.kind === 'device.mode' ? mode(d.to) : String(d.to ?? ''),
      field: has(`id_${d.field}`) ? t(`id_${d.field}` as Key) : String(d.field ?? ''),
      n: Number(d.number ?? 0),
      way: String(d.way ?? ''),
      files: [...((d.files ?? []) as string[]).map(shownPath), ...(Number(d.total) > 5 ? ['…'] : [])].join(', '),
      repaired: Number(d.repaired ?? 0),
      error: has(`err_device_${d.error}`)
        ? t(`err_device_${d.error}` as Key)
        : has(`err_${d.error}`)
          ? t(`err_${d.error}` as Key, { detail: String(d.detail ?? '') })
          : String(d.error ?? ''),
    }
    const key = e.kind === 'data.recipe_changed' ? `ev_data_recipe_${changeOf(d)}` : `ev_${e.kind.replaceAll('.', '_')}`
    // Older events have no list for the end of the sentence.
    return has(key) ? t(key, values).replace(/: ?$/, '') : e.kind
  }
  return { t, has, text, ago, duration, when, error, event, lang, locale }
}

/** Building the formats is slow, and hundreds of rows ask for them. So there is one set for each language. */
const spoken = new Map<Lang, ReturnType<typeof speak>>()

/** Texts, dates and numbers in the language of the user. */
export function useI18n() {
  const lang = usePrefs((s) => s.lang)
  let own = spoken.get(lang)
  if (!own) {
    own = speak(lang)
    spoken.set(lang, own)
  }
  return own
}
