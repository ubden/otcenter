import { Server } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { api } from '../../../api/client'
import { useChange } from '../../../api/queries'
import type { Device, Model, ScreenInput, ScreenMethod, ScreenSettings } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, ErrorNote, Field, Input, Modal, Select } from '../../../ui/base'
import { DeviceArt } from '../../../ui/device'
import { PasswordInput } from '../../../ui/PasswordInput'

export const VNC_PORT = 5900

/** The field with which the form opens, because it is the one that needs a change. */
export type FirstField = 'method' | 'host' | 'port' | 'view_password'

/** The stored settings as input; passwords stay as they are. */
export const inputOf = (s: ScreenSettings | undefined): ScreenInput => ({
  method: s?.method ?? 'vnc',
  host: s?.host ?? '',
  port: s?.port ?? null,
  url: s?.url ?? '',
  seats: s?.seats ?? 1,
  view_password: null,
  control_password: null,
})

export function SettingsForm({
  device,
  model,
  settings,
  own,
  first,
  onClose,
}: {
  device: Device
  model: Model | undefined
  settings: ScreenSettings
  own: boolean
  first: FirstField
  onClose: () => void
}) {
  const { t } = useI18n()
  const form = useRef<HTMLFormElement>(null)
  // After the dialog, which begins with its first field.
  useEffect(() => {
    const field = form.current?.elements.namedItem(first)
    if (field instanceof HTMLElement) field.focus()
  }, [first])
  const [f, setF] = useState(() => inputOf(settings))
  const change = (part: Partial<ScreenInput>) => setF((old) => ({ ...old, ...part }))
  const save = useChange(() => api('PUT', `/devices/${device.id}/screen`, f), 'screen')
  const reset = useChange(() => api('DELETE', `/devices/${device.id}/screen`), 'screen')
  const password = (field: 'view_password' | 'control_password', stored: boolean) => {
    const typed = f[field]
    return (
      <Field
        label={t(`screen_${field}`)}
        hint={
          typed && typed.length > 8 ? (
            <span className="text-warn">{t('screen_password_long')}</span>
          ) : stored && typed === null ? (
            <>
              {t('password_kept')}{' '}
              <button type="button" className="text-accent hover:underline" onClick={() => change({ [field]: '' })}>
                {t('screen_password_forget')}
              </button>
            </>
          ) : stored && typed === '' ? (
            t('screen_password_removed')
          ) : (
            t(`screen_${field}_hint`)
          )
        }
      >
        <PasswordInput
          name={field}
          autoComplete="new-password"
          value={typed ?? ''}
          placeholder={stored && typed === null ? '••••••••' : ''}
          onChange={(e) => change({ [field]: e.target.value || null })}
        />
      </Field>
    )
  }
  return (
    <Modal
      title={t('screen_settings')}
      onClose={onClose}
      aside={<Path device={device} model={model} input={f} />}
      footer={
        <>
          {own && (
            <Button
              variant="quiet"
              className="mr-auto"
              busy={reset.isPending}
              onClick={() => reset.mutate(undefined, { onSuccess: onClose })}
            >
              {t('screen_reset')}
            </Button>
          )}
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="screen-settings" variant="primary" busy={save.isPending}>
            {t('save')}
          </Button>
        </>
      }
    >
      <form
        ref={form}
        id="screen-settings"
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <Field label={t('screen_method')}>
          <Select name="method" value={f.method} onChange={(e) => change({ method: e.target.value as ScreenMethod })}>
            <option value="vnc">{t('sm_vnc')}</option>
            <option value="web">{t('sm_web')}</option>
            {f.method === 'vendor_tool' && <option value="vendor_tool">{t('sm_vendor_tool')}</option>}
            <option value="none">{t('sm_none')}</option>
          </Select>
        </Field>
        {f.method === 'web' && (
          <Field label={t('screen_url')} hint={t('screen_url_hint')}>
            <Input
              type="url"
              value={f.url}
              onChange={(e) => change({ url: e.target.value })}
              placeholder={device.host ? `http://${device.host}/` : 'http://192.168.0.10/'}
              className="font-mono"
            />
          </Field>
        )}
        {f.method === 'vnc' && (
          <>
            <div className="grid gap-4 sm:grid-cols-[1fr_110px]">
              <Field label={t('host')} hint={device.host ? t('screen_host_hint') : undefined}>
                <Input
                  name="host"
                  value={f.host}
                  onChange={(e) => change({ host: e.target.value })}
                  placeholder={device.host || '192.168.0.10'}
                  className="font-mono"
                  spellCheck={false}
                />
              </Field>
              <Field label={t('port')}>
                <Input
                  name="port"
                  type="number"
                  min={1}
                  max={65535}
                  value={f.port ?? ''}
                  placeholder={String(VNC_PORT)}
                  onChange={(e) => change({ port: e.target.value ? Number(e.target.value) : null })}
                />
              </Field>
            </div>
            {password('view_password', settings.has_view_password)}
            {password('control_password', settings.has_control_password)}
            <Field label={t('screen_seats')} hint={t('screen_seats_hint')} className="max-w-64">
              <Input
                type="number"
                min={1}
                max={32}
                required
                value={f.seats || ''}
                onChange={(e) => change({ seats: Number(e.target.value) })}
              />
            </Field>
          </>
        )}
        <ErrorNote error={save.error ?? reset.error} />
      </form>
    </Modal>
  )
}

/** Where the settings lead, while they are typed. */
function Path({ device, model, input: f }: { device: Device; model: Model | undefined; input: ScreenInput }) {
  const { t } = useI18n()
  const host = f.host.trim() || device.host
  const address =
    f.method === 'vnc'
      ? `${host || t('screen_no_host')}:${f.port ?? VNC_PORT}`
      : f.method === 'web'
        ? f.url || (host ? `http://${host}/` : t('screen_no_host'))
        : ''
  return (
    <div className="grid flex-1 place-items-center px-6 py-6 max-md:py-4">
      <div className="flex w-full items-center gap-4 md:flex-col md:gap-0">
        <span className="look-device max-md:hidden">
          <DeviceArt model={model} fit={{ w: 300, h: 200 }} />
        </span>
        <span className="look-device md:hidden">
          <DeviceArt model={model} fit={{ w: 96, h: 64 }} />
        </span>
        <span aria-hidden="true" className="h-9 w-0.5 bg-ink/40 max-md:hidden" />
        <p className="min-w-0 md:text-center">
          <code className="block font-mono break-all">{address || t(`sm_${f.method}`)}</code>
          {f.method === 'vnc' && <span className="mt-1 block text-[13px] text-ink-2">{t('screen_path_p')}</span>}
        </p>
        <span aria-hidden="true" className="mt-3 h-9 w-0.5 bg-ink/40 max-md:hidden" />
        <span className="flex items-center gap-2 font-medium max-md:hidden">
          <Server size={17} strokeWidth={1.8} />
          OTCenter
        </span>
      </div>
    </div>
  )
}
