import { type FormEvent, useState } from 'react'
import { api } from '../api/client'
import { useChange } from '../api/queries'
import type { User } from '../api/types'
import { useI18n } from '../i18n'
import { Button, ErrorNote, Field, Input } from '../ui/base'
import { Wordmark } from '../ui/Shell'

export function Login() {
  const { t } = useI18n()
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const login = useChange(() => api<User>('POST', '/auth/login', { username, password }), 'state')
  const submit = (e: FormEvent) => {
    e.preventDefault()
    login.mutate()
  }
  return (
    <div className="grid min-h-full place-items-center p-4">
      <form
        onSubmit={submit}
        className="flex w-full max-w-sm flex-col gap-4 rounded-xl border border-line bg-panel p-6"
      >
        <Wordmark />
        <Field label={t('username')}>
          <Input
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="username"
            required
            autoFocus
          />
        </Field>
        <Field label={t('password')}>
          <Input
            type="password"
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="current-password"
            required
          />
        </Field>
        <ErrorNote error={login.error} />
        <Button type="submit" variant="primary" busy={login.isPending}>
          {t('login')}
        </Button>
        <details className="text-[13px] text-ink-3">
          <summary>{t('login_lost')}</summary>
          <code className="mt-2 block rounded bg-raised px-2 py-1.5 font-mono text-ink-2">
            otcenter reset-password {username || 'admin'}
          </code>
        </details>
      </form>
    </div>
  )
}
