import { ExternalLink } from 'lucide-react'
import type { Entry } from '../../api/queries'
import { useI18n } from '../../i18n'
import { cx, Facts, Heading } from '../../ui/base'
import { AbilityMark } from './AbilityMark'
import { FACTS, useAbilities, useFacts, usePortNames } from './facts'

/** Everything the library knows about one model. */
export function ModelDetails({ entry }: { entry: Entry }) {
  const { t, text } = useI18n()
  const { family: f, model: m } = entry
  const facts = { ...useFacts()(entry), ports: usePortNames()(m.ports) }
  const abilities = useAbilities()(entry)
  return (
    <div className="grid items-start gap-x-14 gap-y-12 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.25fr)]">
      <section>
        <Heading>{t('model_facts')}</Heading>
        <Facts
          rows={FACTS.map((k) => [
            t(k),
            k === 'id_order_code' && facts[k] ? <span className="font-mono text-[13px]">{facts[k]}</span> : facts[k],
          ])}
        />
        {text(m.note) && <p className="mt-4 max-w-prose text-ink-2">{text(m.note)}</p>}
      </section>
      {abilities.length > 0 && (
        <section>
          <Heading>{t('capabilities')}</Heading>
          <ul className="divide-y divide-line border-y border-line">
            {abilities.map((a) => (
              <li key={a.function} className="flex gap-3 py-3">
                <AbilityMark state={a.state} className="mt-[3px]" />
                <div className="min-w-0 flex-1">
                  <p className="flex flex-wrap justify-between gap-x-4">
                    <span className={cx('font-medium', a.state === 'none' && 'text-ink-3')}>
                      {t(`f_${a.function}`)}
                    </span>
                    <span className={a.state === 'ready' ? 'text-ink' : 'text-ink-3'}>{t(`ab_${a.state}`)}</span>
                  </p>
                  {a.proof && <p className="text-[13px] text-ink-3">{a.proof}</p>}
                  {a.notes.map((n) => (
                    <p key={n} className="mt-0.5 max-w-prose text-[13px] text-ink-2">
                      {n}
                    </p>
                  ))}
                </div>
              </li>
            ))}
          </ul>
        </section>
      )}
      {f.sources.length > 0 && (
        <section className="lg:col-span-2">
          <Heading>{t('sources')}</Heading>
          <ul className="grid gap-x-14 gap-y-2.5 sm:grid-cols-2">
            {f.sources.map((s) => (
              <li key={s.url} className="min-w-0">
                <a
                  href={s.url}
                  target="_blank"
                  rel="noreferrer noopener"
                  className="group inline-flex max-w-full items-start gap-1.5"
                >
                  <ExternalLink size={14} className="mt-0.5 shrink-0 text-ink-3 group-hover:text-accent" />
                  <span className="min-w-0">
                    <span className="block text-accent group-hover:underline">{s.title}</span>
                    <span className="block truncate text-[13px] text-ink-3">{new URL(s.url).hostname}</span>
                  </span>
                </a>
              </li>
            ))}
          </ul>
        </section>
      )}
    </div>
  )
}
