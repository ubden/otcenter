import { type FormEvent, useState } from 'react'
import { api } from '../../api/client'
import { useAppState, useChange } from '../../api/queries'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Field } from '../../ui/base'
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
    <div className="flex flex-col gap-6">
      {me && (
        <div className="flex items-center gap-3">
          <Initials name={initials(me.name)} />
          <p className="min-w-0">
            <span className="font-medium">{me.name}</span> <span className="text-ink-3">{me.username}</span>
            <span className="block text-[13px] text-ink-2">
              {t(`r_${me.role}`)}: {t(`r_${me.role}_p`)}
            </span>
          </p>
        </div>
      )}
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
    </div>
  )
}
