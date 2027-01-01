import { useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../../api/client'
import { useBridges, useOrder } from '../../../api/queries'
import { computerOf, offered } from '../../../api/tools'
import type { ComputerImageInput, Device, Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Field, Input, Loading, Modal, Select } from '../../../ui/base'
import { addressOf } from '../../settings/pages'

/** Has a program on the computer itself copy its disk while it works. */
export function MakeImage({ device, onClose }: { device: Device; onClose: () => void }) {
  const { t } = useI18n()
  const bridges = useBridges()
  const [chosen, setChosen] = useState('')
  const [note, setNote] = useState('')
  const choices = (bridges.data ?? []).flatMap((b) => offered(b, 'image').map((tool) => ({ b, tool })))
  const keyOf = ({ b, tool }: (typeof choices)[number]) => `${b.id} ${tool}`
  const choice = choices.find((c) => keyOf(c) === chosen) ?? (choices.length === 1 ? choices[0] : undefined)
  const { start: make } = useOrder((input: ComputerImageInput) =>
    api<Job>('POST', `/devices/${device.id}/card-images/computer`, input),
  )
  return (
    <Modal
      title={t('image_make_h', { name: device.name })}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t(choices.length ? 'cancel' : 'close')}</Button>
          {choices.length > 0 && (
            <Button type="submit" form="make-image" variant="primary" disabled={!choice} busy={make.isPending}>
              {t('image_begin')}
            </Button>
          )}
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <p className="max-w-prose text-ink-2">{t('image_make_p')}</p>
        {!bridges.data ? (
          <Loading className="px-0 py-2 sm:px-0" />
        ) : !choices.length ? (
          <div className="rounded-xl bg-raised px-4 py-3.5">
            <p className="max-w-prose">{t('image_tool_none')}</p>
            <Link to={addressOf('kopruler')} className="mt-1 inline-block font-medium text-accent hover:underline">
              {t('image_tool_how')}
            </Link>
          </div>
        ) : (
          <form
            id="make-image"
            className="flex flex-col gap-4"
            onSubmit={(e) => {
              e.preventDefault()
              if (choice) make.mutate({ bridge: choice.b.id, tool: choice.tool, note }, { onSuccess: onClose })
            }}
          >
            <Field label={t('image_tool')} hint={t('image_right')}>
              <Select value={choice ? keyOf(choice) : ''} onChange={(e) => setChosen(e.target.value)}>
                <option value="">{t('image_tool_choose')}</option>
                {choices.map((c) => (
                  <option key={keyOf(c)} value={keyOf(c)}>
                    {`${computerOf(c.b)}: ${c.tool}`}
                  </option>
                ))}
              </Select>
            </Field>
            <p className="max-w-prose text-[13px] text-ink-2">{t('image_load')}</p>
            <Field label={`${t('note')} (${t('optional')})`} hint={t('card_note_hint')}>
              <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
            </Field>
          </form>
        )}
        <ErrorNote error={make.error} />
      </div>
    </Modal>
  )
}
