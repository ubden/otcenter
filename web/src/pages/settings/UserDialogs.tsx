import { type ReactNode, useState } from 'react'
import { api } from '../../api/client'
import { useChange } from '../../api/queries'
import type { Role, User, UserInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, ErrorNote, Field, Input, Modal } from '../../ui/base'
import { PasswordInput } from '../../ui/PasswordInput'
import { useToasts } from '../../ui/Toasts'
import { ROLES, type UserChange } from './roles'

/** A dialog around one form. */
function FormDialog({
  title,
  action,
  save,
  done,
  onClose,
  children,
}: {
  title: string
  action: string
  save: { isPending: boolean; error: unknown; mutate: (input: undefined, options: { onSuccess: () => void }) => void }
  /** What is told after it worked. */
  done: string
  onClose: () => void
  children: ReactNode
}) {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  return (
    <Modal
      title={title}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t('cancel')}</Button>
          <Button type="submit" form="user-form" variant="primary" busy={save.isPending}>
            {action}
          </Button>
        </>
      }
    >
      <form
        id="user-form"
        className="flex flex-col gap-4"
        onSubmit={(e) => {
          e.preventDefault()
          save.mutate(undefined, {
            onSuccess: () => {
              toast({ text: done })
              onClose()
            },
          })
        }}
      >
        {children}
        <ErrorNote error={save.error} />
      </form>
    </Modal>
  )
}

function RoleChoice({ value, onChange }: { value: Role; onChange: (r: Role) => void }) {
  const { t } = useI18n()
  return (
    <fieldset>
      <legend className="mb-1.5 text-[13px] font-medium text-ink-2">{t('role')}</legend>
      {ROLES.map((r) => (
        <label
          key={r}
          className="-mx-2.5 flex cursor-pointer items-start gap-3 rounded-lg px-2.5 py-2 hover:bg-raised has-checked:bg-raised"
        >
          <input
            type="radio"
            name="role"
            className="mt-1 size-4 accent-ink"
            checked={r === value}
            onChange={() => onChange(r)}
          />
          <span>
            <span className="block font-medium">{t(`r_${r}`)}</span>
            <span className="text-[13px] text-ink-2">{t(`r_${r}_p`)}</span>
          </span>
        </label>
      ))}
    </fieldset>
  )
}

function NewPassword({ label, value, onChange }: { label: string; value: string; onChange: (v: string) => void }) {
  const { t } = useI18n()
  return (
    <Field label={label} hint={t('password_rule')}>
      <PasswordInput
        minLength={10}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        autoComplete="new-password"
        required
      />
    </Field>
  )
}

export function AddUser({ onClose }: { onClose: () => void }) {
  const { t } = useI18n()
  const [f, setF] = useState<UserInput>({ name: '', username: '', password: '', role: 'operator' })
  const create = useChange(() => api('POST', '/users', f), 'users')
  return (
    <FormDialog
      title={t('add_user')}
      action={t('add')}
      save={create}
      done={t('user_added', { name: f.name })}
      onClose={onClose}
    >
      <Field label={t('full_name')}>
        <Input value={f.name} onChange={(e) => setF({ ...f, name: e.target.value })} required />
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
      <NewPassword label={t('password')} value={f.password} onChange={(password) => setF({ ...f, password })} />
      <RoleChoice value={f.role} onChange={(role) => setF({ ...f, role })} />
    </FormDialog>
  )
}

export function ChangeRole({ user, onClose }: { user: User; onClose: () => void }) {
  const { t } = useI18n()
  const [role, setRole] = useState(user.role)
  const body: Omit<UserChange, 'id'> = { role, disabled: user.disabled }
  const save = useChange(() => api('PATCH', `/users/${user.id}`, body), 'users')
  return (
    <FormDialog
      title={`${t('change_role')}: ${user.name}`}
      action={t('save')}
      save={save}
      done={t('saved')}
      onClose={onClose}
    >
      <RoleChoice value={role} onChange={setRole} />
    </FormDialog>
  )
}

export function ResetPassword({ user, onClose }: { user: User; onClose: () => void }) {
  const { t } = useI18n()
  const [password, setPassword] = useState('')
  const save = useChange(() => api('POST', `/users/${user.id}/password`, { password }))
  return (
    <FormDialog
      title={`${t('reset_password')}: ${user.name}`}
      action={t('save')}
      save={save}
      done={t('password_changed')}
      onClose={onClose}
    >
      <NewPassword label={t('new_password')} value={password} onChange={setPassword} />
    </FormDialog>
  )
}
