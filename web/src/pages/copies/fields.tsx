import { type ReactNode, useId } from 'react'
import { useAppState, useIsUnix } from '../../api/queries'
import { useI18n } from '../../i18n'
import { cx, Field, Input } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { exampleOf, isShare, KINDS, type Kind } from './state'
import { PlaceArt } from './Way'

/** What kind of place it is, with a drawing of each. */
export function KindPicker({
  value,
  onChange,
  small,
}: {
  value: Kind
  onChange: (k: Kind) => void
  /** Names only, where the choice is one question among others. */
  small?: boolean
}) {
  const { t } = useI18n()
  const group = useId()
  return (
    <div
      role="radiogroup"
      aria-label={t('copy_f_place_q')}
      className={small ? 'grid grid-cols-3 gap-2' : 'divide-y divide-line border-y border-line'}
    >
      {KINDS.map((k) => {
        const on = k === value
        const input = (
          <input
            id={`${group}${k}`}
            type="radio"
            name={group}
            className="sr-only"
            checked={on}
            onChange={() => onChange(k)}
            // biome-ignore lint/a11y/noAutofocus: the first question of its step
            autoFocus={small && on}
          />
        )
        const focus = 'cursor-pointer has-focus-visible:outline-2 has-focus-visible:outline-accent'
        if (small)
          return (
            <label
              key={k}
              htmlFor={`${group}${k}`}
              className={cx(
                'flex flex-col items-center gap-2 rounded-xl border px-2 pt-3 pb-2.5 text-center text-[13px] leading-snug transition-colors',
                focus,
                on ? 'border-ink bg-panel font-medium' : 'border-line text-ink-2 hover:border-line-strong',
              )}
            >
              {input}
              <PlaceArt place={k} className="h-14 w-16" />
              <span>{t(`copy_kind_${k}`)}</span>
            </label>
          )
        return (
          <label
            key={k}
            htmlFor={`${group}${k}`}
            className={cx('flex items-center gap-4 py-4 outline-offset-2', focus)}
          >
            {input}
            <span
              aria-hidden="true"
              className={cx(
                'size-4.5 shrink-0 rounded-full border transition-[border-width,border-color]',
                on ? 'border-[5.5px] border-ink' : 'border-line-strong',
              )}
            />
            <span className="min-w-0 flex-1">
              <span className="block text-[15px] font-semibold">{t(`copy_kind_${k}`)}</span>
              <span className="mt-0.5 block text-ink-2">{t(`copy_kind_${k}_p`)}</span>
            </span>
            <PlaceArt place={k} className="h-14 w-16" />
          </label>
        )
      })}
    </div>
  )
}

export interface Folder {
  path: string
  username: string
  /** `null` is the stored one. */
  password: string | null
}

/** The folder, and the account that may open it. */
export function FolderFields({
  kind,
  value,
  onChange,
  kept,
  hint,
  account,
  tall,
  autoFocus,
}: {
  kind: Kind
  value: Folder
  onChange: (c: Partial<Folder>) => void
  /** A password is stored already. */
  kept?: boolean
  hint?: ReactNode
  /** What to say about the user, if not the advice for a new place. */
  account?: ReactNode
  tall?: boolean
  autoFocus?: boolean
}) {
  const { t } = useI18n()
  const state = useAppState().data
  const storage = state?.storage ?? state?.suggested_storage
  const unix = useIsUnix()
  const share = isShare(value.path)
  const letter = !unix && kind !== 'disk' && /^[a-z]:/i.test(value.path.trim())
  const high = tall ? 'h-11' : ''
  return (
    <div className="flex flex-col gap-4">
      <Field
        label={t('folder')}
        hint={
          letter
            ? t('copy_f_letter')
            : (hint ?? t(unix && kind !== 'disk' ? 'copy_f_folder_mounted' : `copy_f_folder_${kind}`))
        }
      >
        <Input
          value={value.path}
          onChange={(e) => onChange({ path: e.target.value })}
          placeholder={exampleOf(kind, storage)}
          className={cx('font-mono text-[13px]', high)}
          spellCheck={false}
          autoCapitalize="none"
          autoComplete="off"
          pattern=".*\S.*"
          required
          autoFocus={autoFocus}
        />
      </Field>
      {!unix && (kind !== 'disk' || share) && (
        <div className="grid items-start gap-4 sm:grid-cols-2">
          <Field label={t('username')} hint={account ?? t('copy_f_account')}>
            <Input
              value={value.username}
              onChange={(e) => onChange({ username: e.target.value })}
              spellCheck={false}
              autoCapitalize="none"
              autoComplete="off"
              className={high}
            />
          </Field>
          <Field label={t('password')} hint={kept && value.password === null ? t('copy_f_kept') : undefined}>
            <PasswordInput
              value={value.password ?? ''}
              placeholder={kept && value.password === null ? '••••••••' : undefined}
              onChange={(e) => onChange({ password: e.target.value })}
              autoComplete="new-password"
              className={high}
            />
          </Field>
        </div>
      )}
    </div>
  )
}
