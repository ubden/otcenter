import { FileCode2, X } from 'lucide-react'
import { Link } from 'react-router'
import { useBridges, useDrivers } from '../../api/queries'
import { computerOf, offered } from '../../api/tools'
import type { ProgramWay, Purpose } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Field, Input, Select } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { addressOf } from '../settings/pages'
import type { Options } from './connection'
import { Option } from './Option'

/** The second way into a device where only the maker's own program can take it, on an engineering computer. */
export function ToolFields({
  way,
  password,
  onChange,
  onPassword,
}: {
  way: ProgramWay
  password: string
  onChange: (way: ProgramWay | null) => void
  onPassword: (password: string) => void
}) {
  const { t, text } = useI18n()
  const bridges = useBridges().data ?? []
  const driver = useDrivers().data?.find((d) => d.id === way.driver)
  const options = way.options as Options
  const bridge = bridges.find((b) => b.id === options.bridge)
  const set = (change: Options) => onChange({ ...way, options: { ...options, ...change } })
  const byText = driver?.options.find((o) => o.key === 'by_text')
  const extra = driver?.options.find((o) => o.key === 'extra')
  const program = (key: 'read' | 'write', purpose: Purpose) => {
    const names = offered(bridge, purpose)
    const chosen = options[key] ?? ''
    return (
      <Field
        label={t(`tool_${key}`)}
        hint={bridge && !names.length ? t('tool_none', { name: bridge.name }) : undefined}
      >
        <Select value={chosen} disabled={!bridge} onChange={(e) => set({ [key]: e.target.value })}>
          <option value="">{t(`tool_${key}_none`)}</option>
          {chosen && !names.includes(chosen) && <option value={chosen}>{t('tool_gone', { name: chosen })}</option>}
          {names.map((name) => (
            <option key={name}>{name}</option>
          ))}
        </Select>
      </Field>
    )
  }
  return (
    <section aria-labelledby="program-way" className="flex flex-col gap-4 rounded-[14px] border border-line p-4">
      <div className="flex items-start gap-3">
        <FileCode2 size={20} strokeWidth={1.7} className="mt-0.5 shrink-0 text-accent" aria-hidden="true" />
        <div className="min-w-0 flex-1">
          <h4 id="program-way" className="font-medium">
            {t('tool_way')}
          </h4>
          <p className="text-[13px] text-ink-2">{t('tool_way_p')}</p>
        </div>
        <Button small onClick={() => onChange(null)}>
          <X size={14} />
          {t('remove')}
        </Button>
      </div>
      <div className="grid items-start gap-4 sm:grid-cols-2">
        <Field label={t('tool_computer')} className="sm:col-span-2">
          <Select
            value={options.bridge ?? ''}
            required
            onChange={(e) => {
              const next = bridges.find((b) => b.id === e.target.value)
              // With one program for each direction there is nothing to choose.
              const only = (purpose: Purpose) => {
                const names = offered(next, purpose)
                return names.length === 1 ? names[0]! : ''
              }
              onChange({
                ...way,
                // The stored password belongs to the computer that was chosen before.
                has_password: false,
                options: { ...options, bridge: e.target.value, read: only('read'), write: only('write') },
              })
            }}
          >
            <option value="">{t('tool_choose')}</option>
            {bridges.map((b) => (
              <option key={b.id} value={b.id}>
                {computerOf(b)}
              </option>
            ))}
          </Select>
        </Field>
        {program('read', 'read')}
        {program('write', 'write')}
        {extra && (
          <Field label={`${text(extra.label)} (${t('optional')})`} hint={text(extra.help)} className="sm:col-span-2">
            <Input value={options.extra ?? ''} maxLength={200} onChange={(e) => set({ extra: e.target.value })} />
          </Field>
        )}
        <Field label={`${t('device_user')} (${t('optional')})`}>
          <Input
            value={way.username}
            onChange={(e) => onChange({ ...way, username: e.target.value })}
            autoComplete="off"
          />
        </Field>
        <Field
          label={`${t('device_password')} (${t('optional')})`}
          hint={t(way.has_password ? 'password_kept' : 'tool_password')}
        >
          <PasswordInput value={password} onChange={(e) => onPassword(e.target.value)} autoComplete="new-password" />
        </Field>
        {byText && <Option spec={byText} options={options} onChange={(v) => set({ by_text: v })} />}
      </div>
      {!bridges.length && (
        <p className="text-[13px] text-ink-2">
          {t('tool_no_bridge')}{' '}
          <Link to={addressOf('kopruler')} className="font-medium text-accent hover:underline">
            {t('bridges')}
          </Link>
        </p>
      )}
    </section>
  )
}
