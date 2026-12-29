import { api } from '../../api/client'
import { useChange, useNetwork } from '../../api/queries'
import type { NetworkState } from '../../api/types'
import { useI18n } from '../../i18n'
import { CopyButton, cx, Field, Input, Select, Tick } from '../../ui/base'
import { isPrivate } from './addresses'
import { useDraft } from './draft'
import { DraftForm, Ready } from './parts'

const pairs = (hex: string) => hex.toUpperCase().match(/../g)?.join(':') ?? ''

export const Network = () => <Ready query={useNetwork()}>{(state) => <Access state={state} />}</Ready>

function Access({ state }: { state: NetworkState }) {
  const { t } = useI18n()
  const { draft, change, changed, reset } = useDraft('ag', state.access)
  const save = useChange(() => api('PUT', '/network', draft), 'network')
  const { enabled, port, address } = draft
  const choices = new Set([...state.addresses, ...(address ? [address] : [])])
  const exposed = (address ? [address] : state.addresses).filter((a) => !isPrivate(a))
  return (
    <div className="flex flex-col gap-6">
      <Way state={state} />
      {state.error && (
        <p role="alert" className="rounded-xl bg-fault-soft px-4 py-3 text-fault">
          {t('network_failed', { detail: state.error })}
        </p>
      )}
      <DraftForm
        changed={changed}
        busy={save.isPending}
        error={save.error}
        onReset={() => {
          reset()
          save.reset()
        }}
        onSave={() => save.mutate(undefined, { onSuccess: reset })}
      >
        <Tick label={t('network_on')} checked={enabled} onChange={(e) => change({ enabled: e.target.checked })} />
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t('network_card')}>
            <Select value={address ?? ''} onChange={(e) => change({ address: e.target.value || null })}>
              <option value="">{t('network_card_all')}</option>
              {[...choices].map((a) => (
                <option key={a}>{a}</option>
              ))}
            </Select>
          </Field>
          <Field label={t('port')}>
            <Input
              type="number"
              min={1024}
              max={65535}
              required
              value={port || ''}
              onChange={(e) => change({ port: Number(e.target.value) })}
            />
          </Field>
        </div>
        {enabled && exposed.length > 0 && (
          <p role="alert" className="rounded-xl bg-warn-soft px-4 py-3">
            {t('network_public', { ip: exposed.join(', ') })}
          </p>
        )}
      </DraftForm>
      {state.running && state.fingerprint && (
        <div className="flex flex-col gap-3">
          <p className="text-[13px] text-ink-2">{t('network_firewall')}</p>
          <div>
            <p className="text-[13px] font-medium text-ink-2">{t('network_print')}</p>
            <p className="my-1 font-mono text-[12.5px] break-all">{pairs(state.fingerprint)}</p>
            <CopyButton text={pairs(state.fingerprint)} />
          </div>
          <p className="text-[13px] text-ink-2">{t('network_cert')}</p>
        </div>
      )}
    </div>
  )
}

/** Who reaches this program right now: only this computer, or the plant network too. */
function Way({ state: { running, urls } }: { state: NetworkState }) {
  const { t } = useI18n()
  return (
    <div>
      <div className="flex items-center gap-3 text-[13px] font-medium">
        <span>{t('network_here')}</span>
        <svg viewBox="0 0 200 16" preserveAspectRatio="none" className="h-4 min-w-10 flex-1" aria-hidden="true">
          <path
            d={running ? 'M0 8H200' : 'M0 8H86M114 8H200'}
            stroke="currentColor"
            strokeWidth="2"
            strokeDasharray={running ? undefined : '5 5'}
            vectorEffect="non-scaling-stroke"
            className={running ? 'text-ink' : 'text-line-strong'}
          />
        </svg>
        <span className={cx(!running && 'text-ink-3')}>{t('network_others')}</span>
      </div>
      <p className="mt-2 text-ink-2">{t(running ? 'network_running' : 'network_closed')}</p>
      {running && (
        <ul className="mt-1 flex flex-wrap gap-x-5 gap-y-1 font-mono text-[13px]">
          {urls.map((url) => (
            <li key={url}>{url}</li>
          ))}
        </ul>
      )}
    </div>
  )
}
