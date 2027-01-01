import { X } from 'lucide-react'
import { useMemo, useState } from 'react'
import type { Entry } from '../../../api/queries'
import { useI18n } from '../../../i18n'
import { merged, type Technical } from '../../../technical/resolve'
import { VALUES } from '../../../technical/types'
import { cx, SearchInput } from '../../../ui/base'
import { InPlant } from '../InPlant'
import { findFaults } from './faults'
import { Note, Tips } from './Sockets'
import { Sources } from './Sources'

/** What the device takes and what it gives. */
export function ValuesSheet({ entry, technical, generic }: { entry: Entry; technical: Technical; generic: boolean }) {
  const { t, text } = useI18n()
  const rows = VALUES.flatMap((k) => {
    const value = technical.values[k]
    // The library knows the supply of every model, the documents say more about it.
    const words = value ? text(value) : k === 'supply' ? (entry.model.supply ?? '') : ''
    return words ? [[k, words] as const] : []
  })
  const told = Object.keys(technical.values).length > 0
  return (
    <>
      {!told && <Note>{t(generic ? 'insp_generic' : rows.length ? 'insp_values_few' : 'insp_values_none')}</Note>}
      <dl className="divide-y divide-line border-y border-line empty:hidden">
        {rows.map(([k, words]) => (
          <div key={k} className="py-2.5">
            <dt className="text-[13px] text-ink-2">{t(`value_${k}`)}</dt>
            <dd className="mt-0.5 leading-relaxed whitespace-pre-line">{words}</dd>
          </div>
        ))}
      </dl>
      {told && <Sources maker={technical.sources} />}
    </>
  )
}

/** Lamps and codes that say what is wrong. */
export function FaultsSheet({
  technical,
  generic,
  lamp,
  onLamp,
}: {
  technical: Technical
  generic: boolean
  /** Only what this lamp says. */
  lamp?: string
  onLamp: (lamp: string | undefined) => void
}) {
  const { t, text } = useI18n()
  const [q, setQ] = useState('')
  const { faults } = technical
  const listed = useMemo(
    () =>
      faults.map((f) => ({
        ...f,
        coded: typeof f.sign === 'string',
        sign: typeof f.sign === 'string' ? f.sign : text(f.sign),
      })),
    [faults, text],
  )
  const list = useMemo(
    () =>
      findFaults(
        listed.filter((f) => !lamp || f.lamp === lamp),
        q,
        (f) => `${text(f.meaning)} ${f.remedy ? text(f.remedy) : ''}`,
      ),
    [listed, q, lamp, text],
  )
  if (!faults.length) return <Note>{t(generic ? 'insp_generic' : 'insp_faults_none')}</Note>
  return (
    <>
      {faults.length > 8 && (
        <SearchInput className="w-full" value={q} onChange={setQ} placeholder={t('insp_faults_search')} />
      )}
      {lamp && (
        <button
          type="button"
          onClick={() => onLamp(undefined)}
          className="mt-3 inline-flex h-8 items-center gap-1.5 rounded-full bg-raised px-3 text-[13px] font-medium hover:bg-line"
        >
          {t('insp_faults_lamp', { lamp })}
          <X size={14} />
        </button>
      )}
      <ul className="mt-3 divide-y divide-line border-y border-line">
        {list.map((f, i) => (
          <li key={`${f.sign} ${i}`} className="py-3">
            <p className={cx('font-semibold break-words', f.coded && 'font-mono text-[13px]')}>{f.sign}</p>
            <p className="mt-0.5 leading-relaxed">{text(f.meaning)}</p>
            {f.remedy && (
              <p className="mt-1.5 leading-relaxed text-ink-2">
                <span className="font-medium text-ink">{t('insp_remedy')} </span>
                {text(f.remedy)}
              </p>
            )}
          </li>
        ))}
      </ul>
      {!list.length && <p className="mt-3 text-ink-2">{t('insp_faults_empty')}</p>}
      <Sources maker={merged(list.flatMap((f) => f.sources))} />
    </>
  )
}

/** How the device works, how many of it there are, and what to mind. */
export function DeviceSheet({ entry, technical }: { entry: Entry; technical: Technical }) {
  const { t, text } = useI18n()
  const about = technical.about ?? entry.family.summary
  return (
    <>
      <h3 className="font-semibold">{t('insp_about')}</h3>
      <p className="mt-2 leading-relaxed whitespace-pre-line">{text(about)}</p>
      <InPlant model={entry.model.id} none />
      {entry.family.protocols.length > 0 && (
        <>
          <h3 className="mt-7 font-semibold">{t('protocols')}</h3>
          <ul className="mt-2 divide-y divide-line border-y border-line">
            {entry.family.protocols.map((p) => (
              <li key={p.name} className="py-2.5">
                <p className="flex justify-between gap-4">
                  <span className="font-medium">{p.name}</span>
                  {p.port && <span className="text-[13px] text-ink-2">{t('insp_port', { port: p.port })}</span>}
                </p>
                {text(p.note) && <p className="mt-0.5 text-[13px] leading-relaxed text-ink-2">{text(p.note)}</p>}
              </li>
            ))}
          </ul>
        </>
      )}
      <Tips title={t('insp_tips')} list={technical.tips} />
      <Sources maker={technical.sources} />
    </>
  )
}
