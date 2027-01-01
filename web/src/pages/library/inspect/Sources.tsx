import { ExternalLink } from 'lucide-react'
import { useI18n } from '../../../i18n'
import type { Reference } from '../../../technical/resolve'

/** Where it is written: the documents of the maker, and those of the standard for such a socket. */
export function Sources({ maker, standard = [] }: { maker: Reference[]; standard?: Reference[] }) {
  const { t } = useI18n()
  if (!maker.length && !standard.length) return null
  return (
    <section className="mt-7 border-t border-line pt-4">
      <List name={t('insp_sources_maker')} list={maker} />
      <List name={t('insp_sources_standard')} list={standard} />
    </section>
  )
}

function List({ name, list }: { name: string; list: Reference[] }) {
  if (!list.length) return null
  return (
    <>
      <h3 className="mt-3 mb-1.5 text-[13px] font-medium text-ink-2 first:mt-0">{name}</h3>
      <ul className="flex flex-col gap-2">
        {list.map((s) => (
          <li key={s.url + s.title} className="min-w-0 text-[13px] leading-snug">
            <a
              href={s.url}
              target="_blank"
              rel="noreferrer noopener"
              className="group inline-flex max-w-full items-start gap-1.5"
            >
              <ExternalLink size={13} className="mt-0.5 shrink-0 text-ink-3 group-hover:text-accent" />
              <span className="min-w-0">
                <span className="text-accent group-hover:underline">{s.title}</span>
                {s.where && <span className="block text-ink-3">{s.where}</span>}
              </span>
            </a>
          </li>
        ))}
      </ul>
    </>
  )
}
