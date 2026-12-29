import { type FormEvent, useState } from 'react'
import { api } from '../api/client'
import {
  queryClient,
  useAppState,
  useBackupPolicy,
  useCan,
  useChange,
  useDemo,
  useDevices,
  useScreenPolicy,
  useUsers,
} from '../api/queries'
import type { BackupPolicy, DemoAction, Role, ScreenPolicy, User, UserInput } from '../api/types'
import { useI18n } from '../i18n'
import { type Theme, usePrefs } from '../prefs'
import {
  Button,
  CopyButton,
  ErrorNote,
  Field,
  Input,
  Menu,
  MenuItem,
  Modal,
  Panel,
  Segmented,
  Select,
} from '../ui/base'
import { PageHead } from '../ui/Shell'
import { useToasts } from '../ui/Toasts'
import { Network } from './settings/Network'

const ROLES: Role[] = ['viewer', 'operator', 'engineer', 'admin']

export function SettingsPage() {
  const { t } = useI18n()
  const { theme, lang, set } = usePrefs()
  const version = useAppState().data?.version ?? ''
  const admin = useCan('admin')
  const engineer = useCan('engineer')
  return (
    <>
      <PageHead title={t('nav_settings')} />
      <div className="flex max-w-3xl flex-col gap-4 px-5 pb-8">
        <Panel title={t('set_look')}>
          <div className="flex flex-wrap gap-6 p-4">
            <Labelled label={t('theme')}>
              <Segmented<Theme>
                label={t('theme')}
                value={theme}
                onChange={(v) => set({ theme: v })}
                options={[
                  { value: 'system', label: t('theme_system') },
                  { value: 'light', label: t('theme_light') },
                  { value: 'dark', label: t('theme_dark') },
                ]}
              />
            </Labelled>
            <Labelled label={t('language')}>
              <Segmented
                label={t('language')}
                value={lang}
                onChange={(v) => set({ lang: v })}
                options={[
                  { value: 'tr', label: 'Türkçe' },
                  { value: 'en', label: 'English' },
                ]}
              />
            </Labelled>
          </div>
        </Panel>
        <OwnPassword />
        {admin && <Backups />}
        {admin && <Screens />}
        {admin && <Network />}
        {admin && <Users />}
        {admin && <RecoveryCode />}
        {engineer && <DemoPlant />}
        <Panel title={t('set_about')}>
          <div className="flex flex-col gap-2 p-4 text-ink-2">
            <p>{t('about_p', { version })}</p>
            <p className="text-[13px]">{t('about_marks')}</p>
          </div>
        </Panel>
      </div>
    </>
  )
}

const Labelled = ({ label, children }: { label: string; children: React.ReactNode }) => (
  <div className="flex flex-col gap-1">
    <span className="text-[13px] font-medium text-ink-2">{label}</span>
    {children}
  </div>
)

function OwnPassword() {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  const [current, setCurrent] = useState('')
  const [password, setPassword] = useState('')
  const change = useChange(() => api('POST', '/auth/password', { current, password }))
  const submit = (e: FormEvent) => {
    e.preventDefault()
    change.mutate(undefined, {
      onSuccess: () => {
        setCurrent('')
        setPassword('')
        toast({ text: t('saved') })
      },
    })
  }
  return (
    <Panel title={t('set_account')}>
      <form onSubmit={submit} className="flex flex-col gap-3 p-4">
        <div className="grid gap-3 sm:grid-cols-2">
          <Field label={t('current_password')}>
            <Input
              type="password"
              autoComplete="current-password"
              value={current}
              onChange={(e) => setCurrent(e.target.value)}
              required
            />
          </Field>
          <Field label={t('new_password')} hint={t('password_rule')}>
            <Input
              type="password"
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
    </Panel>
  )
}

function Backups() {
  const saved = useBackupPolicy().data
  // The form starts from the saved values, so it waits for them.
  return saved ? <BackupForm key={JSON.stringify(saved)} saved={saved} /> : null
}

function Screens() {
  const saved = useScreenPolicy().data
  return saved ? <ScreenForm key={JSON.stringify(saved)} saved={saved} /> : null
}

function ScreenForm({ saved }: { saved: ScreenPolicy }) {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  const [p, setP] = useState(saved)
  const save = useChange(() => api('PUT', '/screens/policy', p), 'screen-policy')
  return (
    <Panel title={t('set_screens')}>
      <form
        className="flex flex-col gap-3 p-4"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: () => toast({ text: t('saved') }) })
        }}
      >
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            className="size-4 accent-accent"
            checked={p.record}
            onChange={(e) => setP({ ...p, record: e.target.checked })}
          />
          {t('screens_record')}
        </label>
        <div className="grid gap-3 sm:grid-cols-2">
          <Field label={t('screens_keep')} hint={t('screens_keep_hint')}>
            <Input
              type="number"
              min={1}
              max={3650}
              required
              value={p.keep_days || ''}
              onChange={(e) => setP({ ...p, keep_days: Number(e.target.value) })}
            />
          </Field>
          <Field label={t('screens_idle')} hint={t('screens_idle_hint')}>
            <Input
              type="number"
              min={1}
              max={480}
              required
              value={p.idle_minutes || ''}
              onChange={(e) => setP({ ...p, idle_minutes: Number(e.target.value) })}
            />
          </Field>
        </div>
        <ErrorNote error={save.error} />
        <Button type="submit" busy={save.isPending} className="self-start">
          {t('save')}
        </Button>
      </form>
    </Panel>
  )
}

function BackupForm({ saved }: { saved: BackupPolicy }) {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  const [p, setP] = useState(saved)
  const save = useChange(() => api('PUT', '/backups/policy', p), 'backup-policy')
  const two = (n: number) => String(n).padStart(2, '0')
  return (
    <Panel title={t('set_backups')}>
      <form
        className="flex flex-col gap-3 p-4"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: () => toast({ text: t('saved') }) })
        }}
      >
        <label className="flex items-center gap-2">
          <input
            type="checkbox"
            className="size-4 accent-accent"
            checked={p.enabled}
            onChange={(e) => setP({ ...p, enabled: e.target.checked })}
          />
          {t('policy_enabled')}
        </label>
        <div className="grid gap-3 sm:grid-cols-2">
          <Field label={t('policy_daily')} hint={t('policy_daily_hint')}>
            <Input
              type="time"
              required
              disabled={!p.enabled}
              value={`${two(Math.floor(p.daily_at / 60))}:${two(p.daily_at % 60)}`}
              onChange={(e) => {
                const [h, m] = e.target.value.split(':').map(Number)
                if (h !== undefined && m !== undefined) setP({ ...p, daily_at: h * 60 + m })
              }}
            />
          </Field>
          <Field label={t('policy_check')} hint={t('policy_check_hint')}>
            <Input
              type="number"
              min={1}
              max={1440}
              required
              disabled={!p.enabled}
              value={p.check_minutes || ''}
              onChange={(e) => setP({ ...p, check_minutes: Number(e.target.value) })}
            />
          </Field>
        </div>
        <ErrorNote error={save.error} />
        <Button type="submit" busy={save.isPending} className="self-start">
          {t('save')}
        </Button>
      </form>
    </Panel>
  )
}

function Users() {
  const { t } = useI18n()
  const users = useUsers().data ?? []
  const me = useAppState().data?.user
  const [adding, setAdding] = useState(false)
  const [resetting, setResetting] = useState<User>()
  const update = useChange(
    ({ id, ...body }: { id: string; role: Role; disabled: boolean }) => api('PATCH', `/users/${id}`, body),
    'users',
  )
  return (
    <Panel
      title={t('set_users')}
      actions={
        <Button small onClick={() => setAdding(true)}>
          {t('add_user')}
        </Button>
      }
    >
      <ul className="divide-y divide-line">
        {users.map((u) => (
          <li key={u.id} className="flex flex-wrap items-center gap-3 px-4 py-2">
            <span className="min-w-0 flex-1">
              <span className="block font-medium">{u.name}</span>
              <span className="text-[13px] text-ink-3">
                {u.username}
                {u.disabled && ` · ${t('disabled')}`}
              </span>
            </span>
            <Select
              aria-label={`${t('role')}: ${u.name}`}
              className="w-36"
              value={u.role}
              disabled={u.id === me?.id}
              onChange={(e) => update.mutate({ id: u.id, role: e.target.value as Role, disabled: u.disabled })}
            >
              {ROLES.map((r) => (
                <option key={r} value={r}>
                  {t(`r_${r}`)}
                </option>
              ))}
            </Select>
            <Menu
              trigger={(open, toggle) => (
                <Button
                  small
                  variant="quiet"
                  aria-expanded={open}
                  aria-label={`${t('edit')}: ${u.name}`}
                  onClick={toggle}
                >
                  •••
                </Button>
              )}
            >
              <MenuItem onClick={() => setResetting(u)}>{t('reset_password')}</MenuItem>
              <MenuItem
                danger={!u.disabled}
                disabled={u.id === me?.id}
                onClick={() => update.mutate({ id: u.id, role: u.role, disabled: !u.disabled })}
              >
                {t(u.disabled ? 'enable' : 'disable')}
              </MenuItem>
            </Menu>
          </li>
        ))}
      </ul>
      {update.error && (
        <div className="px-4 pb-3">
          <ErrorNote error={update.error} />
        </div>
      )}
      {adding && <AddUser onClose={() => setAdding(false)} />}
      {resetting && <ResetPassword user={resetting} onClose={() => setResetting(undefined)} />}
    </Panel>
  )
}

function AddUser({ onClose }: { onClose: () => void }) {
  const { t } = useI18n()
  const [f, setF] = useState<UserInput>({ name: '', username: '', password: '', role: 'operator' })
  const create = useChange(() => api('POST', '/users', f), 'users')
  return (
    <Modal
      title={t('add_user')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="add-user" variant="primary" busy={create.isPending}>
            {t('add')}
          </Button>
        </>
      }
    >
      <form
        id="add-user"
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault()
          create.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <Field label={t('full_name')}>
          <Input value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} required autoFocus />
        </Field>
        <Field label={t('username')}>
          <Input
            value={f.username}
            onChange={(e) => setF({ ...f, username: e.target.value })}
            minLength={3}
            pattern="\S+"
            autoComplete="off"
            required
          />
        </Field>
        <Field label={t('password')} hint={t('password_rule')}>
          <Input
            type="password"
            value={f.password}
            onChange={(e) => setF({ ...f, password: e.target.value })}
            minLength={10}
            autoComplete="new-password"
            required
          />
        </Field>
        <Field label={t('role')} hint={t(`r_${f.role}_p`)}>
          <Select value={f.role} onChange={(e) => setF({ ...f, role: e.target.value as Role })}>
            {ROLES.map((r) => (
              <option key={r} value={r}>
                {t(`r_${r}`)}
              </option>
            ))}
          </Select>
        </Field>
        <ErrorNote error={create.error} />
      </form>
    </Modal>
  )
}

function ResetPassword({ user, onClose }: { user: User; onClose: () => void }) {
  const { t } = useI18n()
  const [password, setPassword] = useState('')
  const save = useChange(() => api('POST', `/users/${user.id}/password`, { password }))
  return (
    <Modal
      title={`${t('reset_password')}: ${user.name}`}
      onClose={onClose}
      footer={
        <Button type="submit" form="reset-password" variant="primary" busy={save.isPending}>
          {t('save')}
        </Button>
      }
    >
      <form
        id="reset-password"
        className="flex flex-col gap-3"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, { onSuccess: onClose })
        }}
      >
        <Field label={t('new_password')} hint={t('password_rule')}>
          <Input
            type="password"
            minLength={10}
            value={password}
            onChange={(e) => setPassword(e.target.value)}
            autoComplete="new-password"
            required
            autoFocus
          />
        </Field>
        <ErrorNote error={save.error} />
      </form>
    </Modal>
  )
}

function RecoveryCode() {
  const { t } = useI18n()
  const [code, setCode] = useState<string>()
  const create = useChange(() => api<string>('POST', '/recovery-code'))
  return (
    <Panel title={t('set_recovery')}>
      <div className="flex flex-col items-start gap-3 p-4">
        {code ? (
          <>
            <p className="text-ink-2">{t('recovery_p')}</p>
            <code className="rounded-md bg-raised px-3 py-2 font-mono break-all">{code}</code>
            <CopyButton text={code} />
          </>
        ) : (
          <>
            <p className="max-w-prose text-ink-2">{t('recovery_new_p')}</p>
            <ErrorNote error={create.error} />
            <Button busy={create.isPending} onClick={() => create.mutate(undefined, { onSuccess: setCode })}>
              {t('recovery_new')}
            </Button>
          </>
        )}
      </div>
    </Panel>
  )
}

function DemoPlant() {
  const { t } = useI18n()
  const demo = useDemo().data ?? []
  const devices = useDevices().data ?? []
  const install = useChange(() => api('POST', '/demo'), 'demo', 'devices', 'areas')
  const act = useChange(async ({ host, action, id }: { host: string; action: DemoAction; id?: string }) => {
    await api('POST', `/demo/${host}`, action)
    // Shows the effect at once instead of at the next round.
    if (id)
      await api('POST', `/devices/${id}/check`).catch(() => queryClient.invalidateQueries({ queryKey: ['status'] }))
  })
  return (
    <Panel title={t('set_demo')}>
      {demo.length ? (
        <>
          <p className="px-4 pt-4 text-ink-2">{t('demo_p')}</p>
          <ul className="divide-y divide-line">
            {demo.map((d) => {
              const device = devices.find((x) => x.host === d.host)
              return (
                <li key={d.host} className="flex flex-wrap items-center gap-2 px-4 py-3">
                  <span className="w-44">
                    <span className="block font-medium">{device?.name ?? d.host}</span>
                    <span className="font-mono text-[13px] text-ink-3">{d.host}</span>
                  </span>
                  <span className="flex flex-1 flex-wrap gap-1.5">
                    {d.actions.map((a) => (
                      <Button key={a} small onClick={() => act.mutate({ host: d.host, action: a, id: device?.id })}>
                        {t(`d_${a}`)}
                      </Button>
                    ))}
                  </span>
                </li>
              )
            })}
          </ul>
        </>
      ) : (
        <div className="flex flex-col items-start gap-3 p-4">
          <p className="text-ink-2">{t('demo_none')}</p>
          <ErrorNote error={install.error} />
          <Button busy={install.isPending} onClick={() => install.mutate()}>
            {t('demo_install')}
          </Button>
        </div>
      )}
      {act.error && (
        <div className="px-4 pb-3">
          <ErrorNote error={act.error} />
        </div>
      )}
    </Panel>
  )
}
