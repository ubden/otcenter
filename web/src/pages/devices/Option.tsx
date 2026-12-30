import type { DriverInfo, OptionSpec } from '../../api/types'
import { useI18n } from '../../i18n'
import { Field, Input, Select, Switch, TextArea } from '../../ui/base'
import { applies, type Options, standing, withOption } from './connection'

/** The settings of a driver that have a meaning now. */
export function OptionFields({
  driver,
  options,
  which,
  onChange,
}: {
  driver: DriverInfo
  options: Options
  which: (key: string) => boolean
  onChange: (options: Options) => void
}) {
  const shown = driver.options.filter((o) => which(o.key) && applies(o, driver.options, options))
  if (!shown.length) return null
  return (
    <div className="grid items-start gap-4 sm:grid-cols-2">
      {shown.map((o) => (
        <Option
          key={o.key}
          spec={o}
          options={options}
          onChange={(v) => onChange(withOption(driver.options, options, o.key, v))}
        />
      ))}
    </div>
  )
}

/** One setting of a driver in the form that fits its values. */
export function Option({
  spec,
  options,
  onChange,
}: {
  spec: OptionSpec
  options: Options
  onChange: (value: string) => void
}) {
  const { text } = useI18n()
  const { ask } = spec
  const label = text(spec.label)
  const hint = text(spec.help)
  // A certificate is compared letter by letter, so all of it must be in sight.
  const isPrint = spec.key.endsWith('sha256')
  if (ask === 'switch') {
    const on = standing(spec, options) === 'on'
    return (
      <div className="sm:col-span-2">
        <Switch label={label} hint={hint} on={on} onChange={(v) => onChange(v ? 'on' : 'off')} />
      </div>
    )
  }
  return (
    <Field label={label} hint={hint} className={ask === 'lines' || isPrint ? 'sm:col-span-2' : undefined}>
      {typeof ask === 'object' ? (
        <Select value={standing(spec, options)} onChange={(e) => onChange(e.target.value)}>
          {ask.one_of.map((c) => (
            <option key={c.value} value={c.value}>
              {text(c.label)}
            </option>
          ))}
        </Select>
      ) : ask === 'lines' ? (
        <TextArea
          rows={3}
          value={options[spec.key] ?? ''}
          spellCheck={false}
          className="font-mono text-[13px]"
          onChange={(e) => onChange(e.target.value)}
        />
      ) : (
        <Input
          {...(spec.key === 'port' && { type: 'number', min: 1, max: 65535 })}
          value={options[spec.key] ?? ''}
          placeholder={spec.default}
          spellCheck={false}
          className={isPrint ? 'font-mono text-[12px]' : undefined}
          onChange={(e) => onChange(e.target.value)}
        />
      )}
    </Field>
  )
}
