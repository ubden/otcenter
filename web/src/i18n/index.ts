import { useMemo } from 'react'
import { ApiError } from '../api/client'
import type { Event, Text } from '../api/types'
import { usePrefs } from '../prefs'
import { en } from './en'
import { fill, type Values } from './fill'
import { type Key, tr } from './tr'

export type { Key } from './tr'

/** Texts, dates and numbers in the language of the user. */
export function useI18n() {
  const lang = usePrefs((s) => s.lang)
  return useMemo(() => {
    const words = lang === 'tr' ? tr : en
    const locale = lang === 'tr' ? 'tr-TR' : 'en-GB'
    const relative = new Intl.RelativeTimeFormat(locale, { numeric: 'auto', style: 'short' })
    const t = (key: Key, values?: Values) => (values ? fill(words[key], values) : words[key])
    const has = (key: string): key is Key => key in words

    const unit = (ms: number): [number, 'second' | 'minute' | 'hour' | 'day'] => {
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
      return new Intl.NumberFormat(locale, { style: 'unit', unit: name, unitDisplay: 'long' }).format(value)
    }
    const when = (at: number) => new Date(at).toLocaleString(locale, { dateStyle: 'short', timeStyle: 'medium' })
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
      const values: Values = {
        t: typeof d.after_ms === 'number' ? duration(d.after_ms) : '',
        // Whole sentences stand after each other; names are listed.
        list: told.join(told.some((s) => /[.!?]$/.test(s)) ? ' ' : ', '),
        from: e.kind === 'device.mode' ? mode(d.from) : String(d.from ?? ''),
        to: e.kind === 'device.mode' ? mode(d.to) : String(d.to ?? ''),
        field: has(`id_${d.field}`) ? t(`id_${d.field}` as Key) : String(d.field ?? ''),
        n: Number(d.number ?? 0),
        way: String(d.way ?? ''),
        files: [...((d.files ?? []) as string[]), ...(Number(d.total) > 5 ? ['…'] : [])].join(', '),
        error: has(`err_device_${d.error}`) ? t(`err_device_${d.error}` as Key) : String(d.error ?? ''),
      }
      const key = `ev_${e.kind.replaceAll('.', '_')}`
      return has(key) ? t(key, values) : e.kind
    }
    return { t, has, text, ago, duration, when, error, event, lang, locale }
  }, [lang])
}
