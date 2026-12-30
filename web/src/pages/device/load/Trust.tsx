import { ChevronDown, Download } from 'lucide-react'
import { type ReactNode, useState } from 'react'
import { Link } from 'react-router'
import { apiFile } from '../../../api/client'
import { useTrust } from '../../../api/load'
import { useCan, useChange, useStatus } from '../../../api/queries'
import type { Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, CopyButton, ErrorNote, Field, Heading, Input } from '../../../ui/base'
import { saveFile } from '../../../ui/save'
import { isNewBoard, isTimeServer, LIBRARY_FILE, SETTINGS_FILE, STEPS, settingsPath } from './settings'

/** What a person puts into a board before OTCenter can load it for the first time. */
export function Trust({ device }: { device: Device }) {
  const { t } = useI18n()
  const admin = useCan('admin')
  const { data } = useTrust()
  const isNew = isNewBoard(useStatus(device.id))
  if (!data) return null
  return (
    <section>
      <Heading>{t('load_trust')}</Heading>
      <p className="max-w-prose text-[13px] text-ink-2">{t('load_trust_p')}</p>
      {!data.certificate && (
        <p className="mt-3 max-w-prose text-[13px]">
          {t('load_trust_closed')}{' '}
          {admin && (
            <Link to="/ayarlar/ag" className="font-medium text-accent hover:underline">
              {t('load_to_network')}
            </Link>
          )}
        </p>
      )}
      <SettingsFile device={device} />
      <div className="mt-5 divide-y divide-line border-y border-line">
        <More title={t('load_trust_cable')} open={isNew}>
          <ol className="steps">
            {STEPS.map((step, n) => (
              <li key={step} className="flex gap-3 pb-4">
                <span className="steps-node text-[13px] font-semibold text-ink-2 tabular-nums ring-1 ring-line-strong ring-inset">
                  {n + 1}
                </span>
                <div className="min-w-0 max-w-prose pt-1 text-[13px] [overflow-wrap:anywhere]">
                  {t(step)}
                  {n === 0 && <Library />}
                </div>
              </li>
            ))}
          </ol>
          <p className="max-w-prose text-[13px] text-ink-3">{t('load_trust_care')}</p>
        </More>
        <More title={t('load_trust_values')}>
          <dl className="divide-y divide-line">
            <Value name={t('load_trust_key')} value={data.key} />
            <Value name={t('load_trust_certificate')} value={data.certificate} />
          </dl>
        </More>
      </div>
    </section>
  )
}

function Library() {
  const { t } = useI18n()
  const get = useChange(async () => saveFile(LIBRARY_FILE, await apiFile('/load/library')))
  return (
    <div className="mt-2.5 flex flex-col items-start gap-2">
      <Button busy={get.isPending} onClick={() => get.mutate(undefined)}>
        <Download size={15} />
        {t('load_library_get')}
      </Button>
      <ErrorNote error={get.error} />
    </div>
  )
}

function SettingsFile({ device }: { device: Device }) {
  const { t } = useI18n()
  const [clock, setClock] = useState('')
  const isValid = isTimeServer(clock)
  const get = useChange(async () => saveFile(SETTINGS_FILE, await apiFile(settingsPath(device.id, clock))))
  return (
    <form
      noValidate
      className="mt-4 flex max-w-prose flex-col items-start gap-3"
      onSubmit={(e) => {
        e.preventDefault()
        if (isValid && !get.isPending) get.mutate(undefined)
      }}
    >
      <Field
        label={t('load_trust_clock')}
        hint={t('load_trust_clock_p')}
        error={isValid ? undefined : t('err_invalid_time_server')}
        className="w-full"
      >
        <Input
          value={clock}
          placeholder="pool.ntp.org"
          autoComplete="off"
          spellCheck={false}
          onChange={(e) => setClock(e.target.value)}
        />
      </Field>
      <Button type="submit" busy={get.isPending} disabled={!isValid}>
        <Download size={15} />
        {t('load_trust_get')}
      </Button>
      <ErrorNote error={get.error} />
    </form>
  )
}

function More({ title, open, children }: { title: string; open?: boolean; children: ReactNode }) {
  return (
    <details open={open} className="group">
      <summary className="flex list-none items-center justify-between gap-3 py-2.5 text-[13px] font-medium [&::-webkit-details-marker]:hidden">
        {title}
        <ChevronDown
          size={16}
          aria-hidden="true"
          className="shrink-0 text-ink-3 transition-transform group-open:rotate-180"
        />
      </summary>
      <div className="pt-1 pb-4">{children}</div>
    </details>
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
