import { useState } from 'react'
import { api } from '../../api/client'
import { useBridges, useChange, useNetwork } from '../../api/queries'
import type { Bridge, NetworkState, NewBridge } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, CopyButton, ErrorNote, Field, Input, Modal, Panel, Select } from '../../ui/base'
import { isPrivate } from './addresses'

const pairs = (hex: string) => hex.toUpperCase().match(/../g)?.join(':') ?? ''

export function Network() {
  const state = useNetwork().data
  if (!state) return null
  return (
    <>
      <Access key={JSON.stringify(state.access)} state={state} />
      <Bridges open={state.running} />
    </>
  )
}

function Access({ state }: { state: NetworkState }) {
  const { t } = useI18n()
  const [enabled, setEnabled] = useState(state.access.enabled)
  const [port, setPort] = useState(state.access.port)
  const [address, setAddress] = useState(state.access.address)
  const save = useChange(() => api('PUT', '/network', { enabled, port, address }), 'network')
  const choices = new Set([...state.addresses, ...(address ? [address] : [])])
  const exposed = (address ? [address] : state.addresses).filter((a) => !isPrivate(a))
  return (
    <Panel title={t('set_network')}>
      <form
        className="flex flex-col gap-3 p-4"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate()
        }}
      >
        <p className="max-w-prose text-ink-2">{t('network_p')}</p>
        <div className="flex flex-wrap items-center gap-x-6 gap-y-2">
          <label className="flex items-center gap-2">
            <input
              type="checkbox"
              className="size-4 accent-accent"
              checked={enabled}
              onChange={(e) => setEnabled(e.target.checked)}
            />
            {t('network_on')}
          </label>
          <span className="flex items-center gap-2">
            {t('network_card')}
            <Select
              aria-label={t('network_card')}
              className="w-44"
              value={address ?? ''}
              onChange={(e) => setAddress(e.target.value || null)}
            >
              <option value="">{t('network_card_all')}</option>
              {[...choices].map((a) => (
                <option key={a}>{a}</option>
              ))}
            </Select>
          </span>
          <span className="flex items-center gap-2">
            {t('port')}
            <Input
              type="number"
              aria-label={t('port')}
              className="w-24"
              min={1024}
              max={65535}
              required
              value={port || ''}
              onChange={(e) => setPort(Number(e.target.value))}
            />
          </span>
          <Button type="submit" busy={save.isPending}>
            {t('save')}
          </Button>
        </div>
        {enabled && exposed.length > 0 && (
          <p role="alert" className="max-w-prose rounded-md bg-warn-soft px-3 py-2 text-[13px]">
            {t('network_public', { ip: exposed.join(', ') })}
          </p>
        )}
        <ErrorNote error={save.error} />
        {state.error && (
          <p role="alert" className="rounded-md bg-fault-soft px-3 py-2 text-[13px] text-fault">
            {t('network_failed', { detail: state.error })}
          </p>
        )}
        {state.running && state.fingerprint && (
          <div className="flex flex-col gap-2 rounded-md bg-raised p-3">
            <p>
              {t('network_running')}{' '}
              {state.urls.map((a) => (
                <code key={a} className="mr-3 font-mono text-[13px]">
                  {a}
                </code>
              ))}
            </p>
            <p className="text-[13px] text-ink-2">{t('network_firewall')}</p>
            <p className="text-[13px] font-medium text-ink-2">{t('network_print')}</p>
            <code className="font-mono text-[12.5px] break-all">{pairs(state.fingerprint)}</code>
            <p className="max-w-prose text-[13px] text-ink-2">{t('network_cert')}</p>
          </div>
        )}
      </form>
    </Panel>
  )
}

function Bridges({ open }: { open: boolean }) {
  const { t, ago, error } = useI18n()
  const list = useBridges().data ?? []
  const [adding, setAdding] = useState(false)
  const [removing, setRemoving] = useState<Bridge>()
  const remove = useChange((id: string) => api('DELETE', `/bridges/${id}`), 'bridges', 'watches')
  return (
    <Panel
      title={t('bridges')}
      actions={
        <Button small disabled={!open} onClick={() => setAdding(true)}>
          {t('bridge_add')}
        </Button>
      }
    >
      <p className="max-w-prose px-4 pt-4 pb-3 text-ink-2">
        {t('bridges_p')} {!open && t('bridge_needs_network')}
      </p>
      {list.length > 0 && (
        <ul className="divide-y divide-line border-t border-line">
          {list.map((b) => (
            <li key={b.id} className="flex items-center gap-3 px-4 py-2">
              <span className="min-w-0 flex-1">
                <span className="block font-medium">{b.name}</span>
                <span className="text-[13px] text-ink-3">
                  {b.last_seen
                    ? [b.host, t('bridge_seen', { t: ago(b.last_seen) })].filter(Boolean).join(' · ')
                    : t('bridge_never')}
                </span>
              </span>
              <Button small variant="quiet" onClick={() => setRemoving(b)}>
                {t('remove')}
              </Button>
            </li>
          ))}
        </ul>
      )}
      {adding && <AddBridge onClose={() => setAdding(false)} />}
      {removing && (
        <Confirm
          title={t('bridge_remove')}
          text={t('bridge_remove_q', { name: removing.name })}
          action={t('remove')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => setRemoving(undefined)}
          onConfirm={() => remove.mutate(removing.id, { onSuccess: () => setRemoving(undefined) })}
        />
      )}
    </Panel>
  )
}

function AddBridge({ onClose }: { onClose: () => void }) {
  const { t } = useI18n()
  const [name, setName] = useState('')
  const create = useChange(() => api<NewBridge>('POST', '/bridges', { name }), 'bridges')
  const command = create.data && `otcenter-bridge pair ${create.data.code} --allow "C:\\Projeler"`
  return (
    <Modal
      title={t('bridge_add')}
      wide={!!command}
      onClose={onClose}
      footer={
        command ? (
          <Button onClick={onClose}>{t('close')}</Button>
        ) : (
          <>
            <Button onClick={onClose}>{t('cancel')}</Button>
            <Button type="submit" form="add-bridge" variant="primary" busy={create.isPending}>
              {t('add')}
            </Button>
          </>
        )
      }
    >
      {command ? (
        <div className="flex flex-col items-start gap-3">
          <h3 className="font-semibold">{t('bridge_code_h')}</h3>
          <pre className="w-full rounded-md bg-raised p-3 font-mono text-[12.5px] break-all whitespace-pre-wrap">
            {command}
            {'\notcenter-bridge run'}
          </pre>
          <CopyButton text={command} />
          <p className="max-w-prose text-ink-2">{t('bridge_code_p')}</p>
        </div>
      ) : (
        <form
          id="add-bridge"
          className="flex flex-col gap-4"
          onSubmit={(e) => {
            e.preventDefault()
            create.mutate()
          }}
        >
          <Field label={t('bridge_name')}>
            <Input value={name} maxLength={80} onChange={(e) => setName(e.target.value)} required />
          </Field>
          <ErrorNote error={create.error} />
        </form>
      )}
    </Modal>
  )
}
