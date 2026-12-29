import { Plus, X } from 'lucide-react'
import { useRef } from 'react'
import { useI18n } from '../../i18n'
import { Button, cx, Field, IconButton, Input } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import type { Answers } from './answers'

interface Props {
  a: Answers
  change: (c: Partial<Answers>) => void
}

export function PlantStep({ a, change }: Props) {
  const { t } = useI18n()
  const list = useRef<HTMLFieldSetElement>(null)
  /** Keeps the hands on the keyboard: the next empty line is where typing goes on. */
  const add = () => {
    change({ areas: [...a.areas, ''] })
    requestAnimationFrame(() => [...(list.current?.querySelectorAll('input') ?? [])].at(-1)?.focus())
  }
  return (
    <>
      <Field label={t('plant_name')}>
        <Input
          value={a.plant}
          onChange={(e) => change({ plant: e.target.value })}
          placeholder={t('plant_example')}
          pattern=".*\S.*"
          className="h-11"
          required
          autoFocus
        />
      </Field>
      <fieldset ref={list} className="flex flex-col gap-2">
        <legend className="mb-1 text-[13px] font-medium text-ink-2">
          {t('areas')} <span className="font-normal text-ink-3">({t('optional')})</span>
        </legend>
        {a.areas.map((area, i) => (
          <div key={i} className="flex items-center gap-1">
            <Input
              value={area}
              aria-label={`${t('area')} ${i + 1}`}
              placeholder={i === 0 ? t('area_example') : undefined}
              onChange={(e) => change({ areas: a.areas.map((x, k) => (k === i ? e.target.value : x)) })}
              onKeyDown={(e) => {
                if (e.key !== 'Enter' || !area.trim()) return
                e.preventDefault()
                const next = list.current?.querySelectorAll('input')[i + 1]
                next ? next.focus() : add()
              }}
            />
            <IconButton
              label={`${t('remove')}: ${area || `${t('area')} ${i + 1}`}`}
              className="size-9"
              onClick={() => change({ areas: a.areas.filter((_, k) => k !== i) })}
            >
              <X size={16} />
            </IconButton>
          </div>
        ))}
        <Button variant="quiet" className="-ml-2 self-start" onClick={add}>
          <Plus size={16} />
          {t('add_area')}
        </Button>
      </fieldset>
    </>
  )
}

export const differs = (a: Answers) => a.again !== '' && a.again !== a.password

export function AdminStep({ a, change }: Props) {
  const { t } = useI18n()
  return (
    <div className="grid gap-4 sm:grid-cols-2">
      <Field label={t('full_name')}>
        <Input
          value={a.name}
          onChange={(e) => change({ name: e.target.value })}
          autoComplete="name"
          pattern=".*\S.*"
          className="h-11"
          required
          autoFocus
        />
      </Field>
      <Field label={t('username')}>
        <Input
          value={a.username}
          onChange={(e) => change({ username: e.target.value })}
          autoComplete="username"
          autoCapitalize="none"
          spellCheck={false}
          minLength={3}
          pattern="\S+"
          className="h-11"
          required
        />
      </Field>
      <Field label={t('password')} hint={t('password_rule')}>
        <PasswordInput
          value={a.password}
          onChange={(e) => change({ password: e.target.value })}
          autoComplete="new-password"
          minLength={10}
          className="h-11"
          required
        />
      </Field>
      <Field label={t('password_again')} error={differs(a) ? t('password_differs') : undefined}>
        <PasswordInput
          value={a.again}
          onChange={(e) => change({ again: e.target.value })}
          autoComplete="new-password"
          aria-invalid={differs(a)}
          className="h-11"
          required
        />
      </Field>
    </div>
  )
}

export function StorageStep({ a, change, suggested }: Props & { suggested: string }) {
  const { t } = useI18n()
  return (
    <Field label={t('folder')} hint={t('folder_hint')}>
      <Input
        value={a.storage}
        onChange={(e) => change({ storage: e.target.value })}
        placeholder={suggested}
        className="h-11 font-mono text-[13px]"
        spellCheck={false}
        autoFocus
      />
    </Field>
  )
}

export function FirstStep({ a, change }: Props) {
  const { t } = useI18n()
  return (
    <div role="radiogroup" aria-label={t('setup_first_h')} className="divide-y divide-line border-y border-line">
      {([true, false] as const).map((demo) => (
        <label
          key={String(demo)}
          className="-mx-3 flex cursor-pointer gap-4 rounded-xl px-3 py-5 has-focus-visible:outline-2 has-focus-visible:outline-accent"
        >
          <input
            type="radio"
            name="start"
            className="sr-only"
            checked={a.demo === demo}
            onChange={() => change({ demo })}
            // biome-ignore lint/a11y/noAutofocus: the only question of this step
            autoFocus={a.demo === demo}
          />
          <span
            aria-hidden="true"
            className={cx(
              'mt-0.5 size-4.5 shrink-0 rounded-full border transition-[border-width,border-color]',
              a.demo === demo ? 'border-[5.5px] border-ink' : 'border-line-strong',
            )}
          />
          <span>
            <span className="block text-[15px] font-semibold">{t(demo ? 'setup_demo' : 'setup_empty')}</span>
            <span className="mt-0.5 block text-ink-2">{t(demo ? 'setup_demo_p' : 'setup_empty_p')}</span>
          </span>
        </label>
      ))}
    </div>
  )
}
