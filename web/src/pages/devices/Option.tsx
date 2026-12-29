import type { OptionSpec } from '../../api/types'
import { useI18n } from '../../i18n'
import { Field, Input, Select, Switch, TextArea } from '../../ui/base'
import { type Options, standing } from './connection'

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
  if (ask === 'switch') {
    const on = standing(spec, options) === 'on'
    return (
      <div className="sm:col-span-2">
        <Switch label={label} hint={hint} on={on} onChange={(v) => onChange(v ? 'on' : 'off')} />
      </div>
    )
  }
  return (
    <Field label={label} hint={hint} className={ask === 'lines' ? 'sm:col-span-2' : undefined}>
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
          value={options[spec.key] ?? ''}
          placeholder={spec.default}
          spellCheck={false}
          onChange={(e) => onChange(e.target.value)}
        />
      )}
    </Field>
  )
}
