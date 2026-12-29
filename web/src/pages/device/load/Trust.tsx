import { useTrust } from '../../../api/load'
import { useI18n } from '../../../i18n'
import { CopyButton, Heading } from '../../../ui/base'

/** What a person puts into a board before OTCenter can load it for the first time. */
export function Trust() {
  const { t } = useI18n()
  const { data } = useTrust()
  if (!data) return null
  return (
    <section>
      <Heading>{t('load_trust')}</Heading>
      <p className="max-w-prose text-[13px] text-ink-2">{t('load_trust_p')}</p>
      <dl className="mt-4 divide-y divide-line border-y border-line">
        <Value name={t('load_trust_key')} value={data.key} />
        <Value name={t('load_trust_certificate')} value={data.certificate} />
      </dl>
    </section>
  )
}

function Value({ name, value }: { name: string; value: string | null }) {
  const { t } = useI18n()
  return (
    <div className="flex items-center gap-3 py-2.5">
      <div className="min-w-0 flex-1">
        <dt className="text-[13px] text-ink-3">{name}</dt>
        <dd className={value ? 'truncate font-mono text-[13px]' : 'text-[13px] text-ink-2'} title={value ?? undefined}>
          {value ?? t('load_trust_off')}
        </dd>
      </div>
      {value && <CopyButton text={value} />}
    </div>
  )
}
