import { FileCode2, PlugZap, X } from 'lucide-react'
import { api } from '../../api/client'
import { useChange, useDrivers } from '../../api/queries'
import type { ConnectionResult, ProgramWay } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Field, Input } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { applies, type Options, unknownCertificate, withOption } from './connection'
import { statusOf, TestResult } from './FormStage'
import { DeviceCertificate } from './HostKey'
import { Option } from './Option'

/** The second way into a device: only its program comes over this one. */
export function ProgramFields({
  way,
  host,
  deviceId,
  password,
  onChange,
  onPassword,
}: {
  way: ProgramWay
  host: string
  deviceId: string | undefined
  password: string
  /** Null when the program shall not be read any more. */
  onChange: (way: ProgramWay | null) => void
  onPassword: (password: string) => void
}) {
  const { t, has } = useI18n()
  const driver = useDrivers().data?.find((d) => d.id === way.driver)
  const options = way.options as Options
  const test = useChange((w: ProgramWay) =>
    api<ConnectionResult>('POST', '/devices/test', {
      driver: w.driver,
      host,
      port: w.port,
      options: w.options,
      username: w.username,
      password,
      device_id: way.has_password ? deviceId : null,
      program: true,
    }),
  )
  const change = (c: Partial<ProgramWay>) => {
    test.reset()
    onChange({ ...way, ...c })
  }
  const specs = driver?.options ?? []
  const shown = specs.filter((o) => applies(o, specs, options))
  const certificate = unknownCertificate(test.error)
  const loginHint = `login_hint_${way.driver}`
  return (
    <section aria-labelledby="program-way" className="flex flex-col gap-4 rounded-[14px] border border-line p-4">
      <div className="flex items-start gap-3">
        <FileCode2 size={20} strokeWidth={1.7} className="mt-0.5 shrink-0 text-accent" aria-hidden="true" />
        <div className="min-w-0 flex-1">
          <h4 id="program-way" className="font-medium">
            {t('program_way')}
          </h4>
          <p className="text-[13px] text-ink-2">{t('program_way_p', { name: driver?.name ?? way.driver })}</p>
        </div>
        <Button small onClick={() => onChange(null)}>
          <X size={14} />
          {t('remove')}
        </Button>
      </div>
      <div className="grid items-start gap-4 sm:grid-cols-2">
        {driver?.needs_credentials && (
          <>
            <Field label={t('device_user')}>
              <Input value={way.username} onChange={(e) => change({ username: e.target.value })} autoComplete="off" />
            </Field>
            <Field
              label={t('device_password')}
              hint={way.has_password ? t('password_kept') : has(loginHint) && t(loginHint)}
            >
              <PasswordInput
                value={password}
                onChange={(e) => {
                  test.reset()
                  onPassword(e.target.value)
                }}
                autoComplete="new-password"
              />
            </Field>
          </>
        )}
        {shown.map((o) => (
          <Option
            key={o.key}
            spec={o}
            options={options}
            onChange={(v) => change({ options: withOption(specs, options, o.key, v) })}
          />
        ))}
        <Field label={t('port')}>
          <Input
            type="number"
            min={1}
            max={65535}
            value={way.port ?? ''}
            placeholder={String(driver?.default_port ?? '')}
            onChange={(e) => change({ port: e.target.value ? Number(e.target.value) : null })}
          />
        </Field>
      </div>
      <div aria-live="polite">
        {certificate ? (
          <DeviceCertificate
            seen={certificate}
            changed={!!options.tls_sha256}
            onAccept={() => {
              const next = { ...way, options: { ...options, tls_sha256: certificate } }
              change(next)
              test.mutate(next)
            }}
          />
        ) : (
          <ErrorNote error={test.error} />
        )}
        {test.data && <TestResult status={statusOf(test.data, test.submittedAt)} driver={way.driver} />}
      </div>
      <Button className="self-end" busy={test.isPending} disabled={!host.trim()} onClick={() => test.mutate(way)}>
        {!test.isPending && <PlugZap size={16} />}
        {t(test.isPending ? 'testing' : 'test_connection')}
      </Button>
    </section>
  )
}
