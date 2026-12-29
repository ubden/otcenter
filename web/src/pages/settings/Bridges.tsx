import { useState } from 'react'
import { api } from '../../api/client'
import { useBridges, useChange, useNetwork, useWatches } from '../../api/queries'
import type { Bridge, NewBridge } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, CopyButton, ErrorNote, Field, Input, Modal } from '../../ui/base'
import { Ready } from './parts'

export const Bridges = () => <Ready query={useBridges()}>{(list) => <BridgeList list={list} />}</Ready>

function BridgeList({ list }: { list: Bridge[] }) {
  const { t, ago, error } = useI18n()
  const open = useNetwork().data?.running
  const watches = useWatches().data
  const [adding, setAdding] = useState(false)
  const [removing, setRemoving] = useState<Bridge>()
  const remove = useChange((id: string) => api('DELETE', `/bridges/${id}`), 'bridges', 'watches')
  return (
    <>
      {list.length > 0 && (
        <ul className="mb-5 divide-y divide-line border-y border-line">
          {list.map((b) => (
            <li key={b.id} className="flex items-center gap-3 py-2.5">
              <span className="min-w-0 flex-1">
                <span className="block font-medium">{b.name}</span>
                <span className="block text-[13px] text-ink-2">
                  {b.last_seen
                    ? [b.host, t('bridge_seen', { t: ago(b.last_seen) })].filter(Boolean).join(' · ')
                    : t('bridge_never')}
                </span>
                {watches?.some((w) => w.bridge_id === b.id) && (
                  <span className="block text-[13px] break-all text-ink-3">
                    {watches
                      .filter((w) => w.bridge_id === b.id)
                      .map((w) => w.path)
                      .join(', ')}
                  </span>
                )}
              </span>
              <Button small variant="quiet" onClick={() => setRemoving(b)}>
                {t('remove')}
              </Button>
            </li>
          ))}
        </ul>
      )}
      <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
        <Button disabled={!open} onClick={() => setAdding(true)}>
          {t('bridge_add')}
        </Button>
        {!open && <p className="text-ink-2">{t('bridge_needs_network')}</p>}
      </div>
      {adding && <AddBridge onClose={() => setAdding(false)} />}
      {removing && (
        <Confirm
          title={t('bridge_remove')}
          text={t('bridge_remove_q', { name: removing.name })}
          action={t('remove')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={() => {
            remove.reset()
            setRemoving(undefined)
          }}
          onConfirm={() => remove.mutate(removing.id, { onSuccess: () => setRemoving(undefined) })}
        />
      )}
    </>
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
          <pre className="w-full rounded-xl bg-raised p-4 font-mono text-[12.5px] break-all whitespace-pre-wrap">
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
