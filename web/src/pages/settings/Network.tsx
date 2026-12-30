import { api } from '../../api/client'
import { useChange, useNetwork } from '../../api/queries'
import type { NetworkState } from '../../api/types'
import { useI18n } from '../../i18n'
import { CopyButton, Heading, Input, Select, Tick } from '../../ui/base'
import { Mark } from '../../ui/device'
import { StageSurface } from '../../ui/stage'
import { Way } from '../copies/Way'
import { useDraft } from './draft'
import { exposedOf } from './now'
import { DraftForm, Ready, Setting } from './parts'

const pairs = (hex: string) => hex.toUpperCase().match(/../g)?.join(':') ?? ''

export const Network = () => <Ready query={useNetwork()}>{(state) => <Access state={state} />}</Ready>

function Access({ state }: { state: NetworkState }) {
  const { t } = useI18n()
  const { draft, change, changed, reset } = useDraft('ag', state.access)
  const save = useChange(() => api('PUT', '/network', draft), 'network')
  const { enabled, port, address } = draft
  const choices = new Set([...state.addresses, ...(address ? [address] : [])])
  const exposed = exposedOf(address, state.addresses)
  return (
    <div className="flex flex-col gap-10">
      <Reach state={state} />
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
        <Tick
          className="font-medium"
          label={t('network_on')}
          checked={enabled}
          onChange={(e) => change({ enabled: e.target.checked })}
        />
        <Setting label={t('network_card')} hint={t('network_card_p')}>
          {(links) => (
            <Select
              {...links}
              className="w-52 max-w-full"
              value={address ?? ''}
              onChange={(e) => change({ address: e.target.value || null })}
            >
              <option value="">{t('network_card_all')}</option>
              {[...choices].map((a) => (
                <option key={a}>{a}</option>
              ))}
            </Select>
          )}
        </Setting>
        <Setting label={t('port')}>
          {(links) => (
            <Input
              {...links}
              type="number"
              min={1024}
              max={65535}
              required
              className="w-32 tabular-nums"
              value={port || ''}
              onChange={(e) => change({ port: Number(e.target.value) })}
            />
          )}
        </Setting>
        {enabled && exposed.length > 0 && (
          <p role="alert" className="flex gap-2.5">
            <Mark c="warning" size={16} className="mt-0.5" />
            <span className="min-w-0 max-w-prose">{t('network_public', { ip: exposed.join(', ') })}</span>
          </p>
        )}
      </DraftForm>
      {state.running && state.fingerprint && (
        <section className="max-w-3xl">
          <Heading>{t('network_first_h')}</Heading>
          <p className="max-w-prose text-ink-2">{t('network_cert')}</p>
          <div className="my-4 rounded-xl bg-raised px-4 py-3">
            <p className="text-[13px] text-ink-2">{t('network_print')}</p>
            <p className="mt-1 mb-3 font-mono text-[12.5px] leading-relaxed break-all">{pairs(state.fingerprint)}</p>
            <CopyButton text={pairs(state.fingerprint)} />
          </div>
          <p className="max-w-prose text-ink-2">{t('network_firewall')}</p>
        </section>
      )}
    </div>
  )
}

/** Who reaches this program right now: only this computer, or the plant network too. */
function Reach({ state: { running, urls, error } }: { state: NetworkState }) {
  const { t } = useI18n()
  return (
    <div className="max-w-3xl overflow-hidden rounded-2xl border border-line bg-panel shadow-panel">
      <StageSurface morph={false} className="px-4 pt-6 pb-4 sm:px-7">
        <div className="relative z-2">
          <Way
            from={{ place: 'here', name: t('network_here'), on: true }}
            to={{ place: 'computer', name: t('network_others'), on: running }}
            wire={error ? 'cut' : running ? 'whole' : 'none'}
            mark={error ? 'fault' : undefined}
          />
        </div>
      </StageSurface>
      <div className="px-5 py-5 sm:px-7">
        {error ? (
          <p role="alert" className="flex gap-2 font-medium text-fault">
            <Mark c="fault" className="mt-0.5" />
            <span className="min-w-0 [overflow-wrap:anywhere]">{t('network_failed', { detail: error })}</span>
          </p>
        ) : (
          <p role="status" className="text-ink-2">
            {t(running ? 'network_running' : 'network_closed')}
          </p>
        )}
        {running && (
          <ul className="mt-2 flex flex-col gap-1.5">
            {urls.map((url) => (
              <li key={url} className="flex flex-wrap items-center gap-x-3 gap-y-1">
                <span className="min-w-0 font-mono [overflow-wrap:anywhere]">{url}</span>
                <CopyButton text={url} />
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  )
}
