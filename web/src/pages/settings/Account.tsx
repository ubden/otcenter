import { type FormEvent, useState } from 'react'
import { api } from '../../api/client'
import { useAppState, useChange } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Field, Heading } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { initials } from '../../ui/Shell'
import { useToasts } from '../../ui/Toasts'
import { useMarkUnsaved } from './draft'
import { Initials } from './parts'

export function Account() {
  const { t } = useI18n()
  const me = useAppState().data?.user
  const toast = useToasts((s) => s.show)
  const [current, setCurrent] = useState('')
  const [password, setPassword] = useState('')
  // The browser may fill in the current password by itself, so only the new one counts.
  useMarkUnsaved('hesap', !!password)
  const change = useChange(() => api('POST', '/auth/password', { current, password }))
  const submit = (e: FormEvent) => {
    e.preventDefault()
    change.mutate(undefined, {
      onSuccess: () => {
        setCurrent('')
        setPassword('')
        toast({ text: t('password_changed') })
      },
    })
  }
  return (
    <div className="flex max-w-3xl flex-col gap-10">
      {me && (
        <div className="flex items-center gap-4 border-y border-line py-5">
          <Initials name={initials(me.name)} large />
          <div className="min-w-0">
            <p className="text-xl leading-snug font-semibold tracking-[-0.01em] break-words">{me.name}</p>
            <p className="text-ink-2">
              {me.username} · {t(`r_${me.role}`)}
            </p>
            <p className="mt-0.5 max-w-prose text-[13px] text-ink-3">{t(`r_${me.role}_p`)}</p>
          </div>
        </div>
      )}
      <section>
        <Heading>{t('change_password')}</Heading>
        <form onSubmit={submit} className="flex flex-col gap-4">
          <div className="grid gap-4 sm:grid-cols-2">
            <Field label={t('current_password')}>
              <PasswordInput
                autoComplete="current-password"
                value={current}
                onChange={(e) => setCurrent(e.target.value)}
                required
              />
            </Field>
            <Field label={t('new_password')} hint={t('password_rule')}>
              <PasswordInput
                autoComplete="new-password"
                minLength={10}
                value={password}
                onChange={(e) => setPassword(e.target.value)}
                required
              />
            </Field>
          </div>
          <ErrorNote error={change.error} />
          <Button type="submit" busy={change.isPending} className="self-start">
            {t('change_password')}
          </Button>
        </form>
      </section>
    </div>
  )
}
