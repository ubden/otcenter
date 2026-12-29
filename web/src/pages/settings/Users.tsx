import { Ellipsis } from 'lucide-react'
import { useState } from 'react'
import { api } from '../../api/client'
import { useAppState, useChange, useUsers } from '../../api/queries'
import type { Account, Role, User } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, ErrorNote, IconButton, Menu, MenuItem } from '../../ui/base'
import { initials } from '../../ui/Shell'
import { useToasts } from '../../ui/Toasts'
import { Initials, Ready } from './parts'
import { ROLES, type UserChange } from './roles'
import { AddUser, ChangeRole, ResetPassword } from './UserDialogs'

export const Users = () => <Ready query={useUsers()}>{(users) => <UserList users={users} />}</Ready>

/** Everybody below the role they have, so that each role says once what it allows. */
function UserList({ users }: { users: Account[] }) {
  const { t, error } = useI18n()
  const toast = useToasts((s) => s.show)
  const [open, setOpen] = useState<{ dialog: 'role' | 'password' | 'delete'; user: User }>()
  const [adding, setAdding] = useState(false)
  const update = useChange(({ id, ...body }: UserChange) => api('PATCH', `/users/${id}`, body), 'users')
  const remove = useChange((id: string) => api('DELETE', `/users/${id}`), 'users')
  const close = () => setOpen(undefined)
  return (
    <>
      <div className="flex flex-col gap-6">
        {ROLES.toReversed().map((role) => (
          <RoleGroup
            key={role}
            role={role}
            users={users.filter((u) => u.role === role)}
            onRole={(user) => setOpen({ dialog: 'role', user })}
            onPassword={(user) => setOpen({ dialog: 'password', user })}
            onDelete={(user) => {
              remove.reset()
              setOpen({ dialog: 'delete', user })
            }}
            onClosed={({ id, role: same, name }, disabled) =>
              update.mutate(
                { id, role: same, disabled },
                { onSuccess: () => toast({ text: t(disabled ? 'user_closed' : 'user_opened', { name }) }) },
              )
            }
          />
        ))}
        <ErrorNote error={update.error} />
        <Button className="self-start" onClick={() => setAdding(true)}>
          {t('add_user')}
        </Button>
      </div>
      {adding && <AddUser onClose={() => setAdding(false)} />}
      {open?.dialog === 'role' && <ChangeRole user={open.user} onClose={close} />}
      {open?.dialog === 'password' && <ResetPassword user={open.user} onClose={close} />}
      {open?.dialog === 'delete' && (
        <Confirm
          title={t('delete_user')}
          text={t('delete_user_q', { name: open.user.name })}
          action={t('delete')}
          busy={remove.isPending}
          error={remove.error ? error(remove.error) : undefined}
          onClose={close}
          onConfirm={() =>
            remove.mutate(open.user.id, {
              onSuccess: () => {
                toast({ text: t('user_deleted', { name: open.user.name }) })
                close()
              },
            })
          }
        />
      )}
    </>
  )
}

function RoleGroup({
  role,
  users,
  onRole,
  onPassword,
  onDelete,
  onClosed,
}: {
  role: Role
  users: Account[]
  onRole: (u: User) => void
  onPassword: (u: User) => void
  onDelete: (u: User) => void
  onClosed: (u: User, disabled: boolean) => void
}) {
  const { t, locale } = useI18n()
  const me = useAppState().data?.user
  const said = (at: number) => new Date(at).toLocaleString(locale, { dateStyle: 'medium', timeStyle: 'short' })
  return (
    <section>
      <h3 className="font-medium">{t(`r_${role}`)}</h3>
      <p className="text-[13px] text-ink-2">{t(`r_${role}_p`)}</p>
      {users.length > 0 && (
        <ul className="mt-2 divide-y divide-line border-y border-line">
          {users.map((u) => (
            <li key={u.id} className="flex items-center gap-3 py-2.5">
              <Initials name={initials(u.name)} off={u.disabled} />
              <p className="min-w-0 flex-1">
                <span className="font-medium break-words">{u.name}</span>
                {u.id === me?.id && <span className="ml-2 text-[13px] text-ink-3">{t('user_you')}</span>}
                <span className="block text-[13px] break-words text-ink-3">
                  {[
                    u.username,
                    u.last_login ? t('user_last', { when: said(u.last_login) }) : t('user_never'),
                    u.disabled && t('user_off'),
                  ]
                    .filter(Boolean)
                    .join(' · ')}
                </span>
              </p>
              <Menu
                trigger={(open, toggle) => (
                  <IconButton label={`${t('edit')}: ${u.name}`} aria-expanded={open} onClick={toggle}>
                    <Ellipsis size={18} />
                  </IconButton>
                )}
              >
                <MenuItem disabled={u.id === me?.id} onClick={() => onRole(u)}>
                  {t('change_role')}
                </MenuItem>
                <MenuItem onClick={() => onPassword(u)}>{t('reset_password')}</MenuItem>
                <MenuItem disabled={u.id === me?.id} onClick={() => onClosed(u, !u.disabled)}>
                  {t(u.disabled ? 'enable' : 'disable')}
                </MenuItem>
                <MenuItem danger disabled={u.id === me?.id} onClick={() => onDelete(u)}>
                  {t('delete')}
                </MenuItem>
              </Menu>
            </li>
          ))}
        </ul>
      )}
    </section>
  )
}
