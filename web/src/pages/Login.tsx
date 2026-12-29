import { ChevronRight } from 'lucide-react'
import { type FormEvent, useEffect, useRef, useState } from 'react'
import { ApiError, api } from '../api/client'
import { useAppState, useChange } from '../api/queries'
import type { User } from '../api/types'
import { useI18n } from '../i18n'
import { Button, CopyButton, ErrorNote, Field, Input } from '../ui/base'
import { clock, useSeconds } from '../ui/clock'
import { PasswordInput } from '../ui/PasswordInput'
import { Wordmark } from '../ui/Shell'
import { still } from '../ui/scroll'
import { DISPLAY } from '../ui/stage'
import type { Rail } from './entry/arrange'
import { DEVICES } from './entry/devices'
import { enter } from './entry/enter'
import { Frame } from './entry/Frame'
import { Wall } from './entry/Wall'

const { s71516, s7315, m580, dvp32, m340, tp900, s71214, gateway } = DEVICES
const RAILS: Rail[] = [
  [s71516, s7315, m580, dvp32, m340],
  [tp900, s71214, gateway],
].map((list, i) => ({ key: String(i), devices: list.map((model) => ({ model })) }))

export function Login() {
  const { t } = useI18n()
  const state = useAppState()
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const [lock, setLock] = useState<{ name: string; until: number }>()
  const [now, setNow] = useState(Date.now)
  const field = useRef<HTMLInputElement>(null)
  const login = useChange(() => api<User>('POST', '/auth/login', { username, password }))
  const code = login.error instanceof ApiError ? login.error.code : undefined
  const lost = state.isError || code === 'server_unreachable'
  // The server locks a name, not the computer: somebody else can still sign in here.
  const left = lock && lock.name === username.toLowerCase() ? lock.until - now : 0
  const locked = left > 0

  useSeconds(() => setNow(Date.now()))
  useEffect(() => {
    if (!lost) return
    const again = setInterval(async () => {
      if (!(await state.refetch()).isError) login.reset()
    }, 3000)
    return () => clearInterval(again)
  }, [lost, state.refetch, login.reset])

  const submit = (e: FormEvent) => {
    e.preventDefault()
    if (locked) return
    login.mutate(undefined, {
      onSuccess: enter,
      onError: (error) => {
        if (!(error instanceof ApiError)) return
        if (error.code === 'too_many_attempts') {
          setNow(Date.now())
          setLock({ name: username.toLowerCase(), until: Date.now() + Number(error.detail) * 1000 })
        }
        if (error.code === 'wrong_login') {
          field.current?.select()
          if (!still()) field.current?.animate({ translate: ['0', '-5px', '4px', '-2px', '0'] }, 260)
        }
      },
    })
  }

  return (
    <Frame
      stage={
        <>
          <div className="px-5 pt-5 sm:px-8 sm:pt-7">
            <Wordmark />
          </div>
          {/* Only a picture: these are not the devices of this plant. */}
          <div aria-hidden="true" className="flex min-h-0 flex-1 flex-col">
            <Wall rails={RAILS} awake={!lost} />
          </div>
        </>
      }
    >
      <h1 className={DISPLAY}>{t('login_h')}</h1>
      <p className="mt-2 text-ink-2">
        <span className="font-mono text-[13px]">{location.host}</span>
        {state.data?.demo && ` · ${t('setup_demo')}`}
      </p>
      <form onSubmit={submit} className="mt-8 flex flex-col gap-4">
        <Field label={t('username')}>
          <Input
            value={username}
            onChange={(e) => setUsername(e.target.value)}
            autoComplete="username"
            autoCapitalize="none"
            spellCheck={false}
            className="h-11"
            required
            autoFocus
          />
        </Field>
        <Field label={t('password')} error={code === 'wrong_login' ? t('err_wrong_login') : undefined}>
          <PasswordInput
            ref={field}
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="current-password"
            className="h-11"
            required
          />
        </Field>
        {locked ? (
          <p role="alert" className="text-[13px] text-warn">
            {t('login_locked', { name: username })}
          </p>
        ) : lost ? (
          <p role="alert" className="text-[13px] text-offline">
            {t('login_lost_server')}
          </p>
        ) : (
          code !== 'wrong_login' && code !== 'too_many_attempts' && <ErrorNote error={login.error} />
        )}
        <Button
          type="submit"
          variant="primary"
          busy={login.isPending || login.isSuccess}
          disabled={locked || lost}
          className="mt-2 h-11"
        >
          {locked ? <span className="tabular-nums">{t('login_wait', { t: clock(left + 999) })}</span> : t('login')}
        </Button>
      </form>
      <details className="group mt-8 border-t border-line pt-4 text-[13px]">
        <summary className="flex min-h-8 cursor-pointer list-none items-center gap-1.5 font-medium text-ink-2 hover:text-ink">
          <ChevronRight size={15} className="transition-transform group-open:rotate-90" />
          {t('login_lost')}
        </summary>
        <div className="flex flex-col gap-2 pt-1 pl-5.5 text-ink-2">
          <p>{t('login_lost_user')}</p>
          <p>{t('login_lost_admin')}</p>
          <div className="flex flex-wrap items-center gap-2">
            <code className="rounded-[10px] bg-raised px-3 py-1.5 font-mono break-all text-ink">
              otcenter reset-password {username || 'admin'}
            </code>
            <CopyButton text={`otcenter reset-password ${username || 'admin'}`} />
          </div>
        </div>
      </details>
    </Frame>
  )
}
