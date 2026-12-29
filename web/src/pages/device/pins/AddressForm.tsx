import { type FormEvent, useState } from 'react'
import { api } from '../../../api/client'
import { useChange } from '../../../api/queries'
import type { Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, Field, Input } from '../../../ui/base'

/** How the first addresses of a small controller are written in each protocol. */
const EXAMPLE: Record<string, string> = {
  s7: 'I0.0:16, Q0.0:16',
  modbus: 'DI0:16, CO0:16',
  slmp: 'X0:16, Y0:16',
  fins: 'CIO0.00:12, CIO100.00:8',
  fatek: 'X0:14, Y0:10',
  xgt: 'P0000:16, P0040:16',
}

/** Tells OTCenter which terminals the controller has. */
export function AddressForm({ device, onDone }: { device: Device; onDone?: () => void }) {
  const { t, error } = useI18n()
  const example = EXAMPLE[device.driver ?? ''] ?? EXAMPLE.s7!
  const [io, setIo] = useState(device.options.io ?? '')
  const save = useChange(
    () => api<Device>('PUT', `/devices/${device.id}`, { ...device, options: { ...device.options, io: io.trim() } }),
    'devices',
  )
  const submit = (e: FormEvent) => {
    e.preventDefault()
    save.mutate(undefined, { onSuccess: onDone })
  }
  return (
    <form onSubmit={submit} className="flex w-full max-w-xl flex-wrap items-start gap-3 text-left">
      <Field
        label={t('pins_addresses')}
        hint={t('pins_addresses_hint', { example })}
        error={save.error ? error(save.error) : undefined}
        className="flex-1 basis-72"
      >
        <Input
          value={io}
          onChange={(e) => setIo(e.target.value)}
          placeholder={example}
          spellCheck={false}
          autoComplete="off"
          className="font-mono"
        />
      </Field>
      <span className="flex gap-2 pt-6">
        <Button type="submit" variant="primary" busy={save.isPending} disabled={!io.trim() && !device.options.io}>
          {t('save')}
        </Button>
        {onDone && <Button onClick={onDone}>{t('cancel')}</Button>}
      </span>
    </form>
  )
}
