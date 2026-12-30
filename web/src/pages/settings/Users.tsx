import { Ellipsis, Plus } from 'lucide-react'
import { useRef, useState } from 'react'
import { api } from '../../api/client'
import { useAppState, useChange, useUsers } from '../../api/queries'
import type { Account, Role, User } from '../../api/types'
import { useI18n } from '../../i18n'
import { useAddress, useTypedText } from '../../ui/address'
import { Button, Chip, Chips, Confirm, ErrorNote, IconButton, Menu, MenuItem, SearchInput } from '../../ui/base'
import { initials } from '../../ui/Shell'
import { useToasts } from '../../ui/Toasts'
import { MANY, partOf, siftUsers } from './lists'
import { Initials, Pager, Ready, Typed } from './parts'
import { ROLES, type UserChange } from './roles'
import { AddUser, ChangeRole, ResetPassword } from './UserDialogs'

const PAGE = 25

export const Users = () => <Ready query={useUsers()}>{(users) => <UserList users={users} />}</Ready>

/** Everybody below the role they have, so that each role says once what it allows. */
function UserList({ users }: { users: Account[] }) {
  const { t, error, locale } = useI18n()
  const toast = useToasts((s) => s.show)
  const [params, change] = useAddress()
  const [q, setQ] = useTypedText('ara')
  const [page, setPage] = useState(1)
  const [open, setOpen] = useState<{ dialog: 'role' | 'password' | 'delete'; user: User }>()
  const [adding, setAdding] = useState(false)
  const box = useRef<HTMLDivElement>(null)
  const update = useChange(({ id, ...body }: UserChange) => api('PATCH', `/users/${id}`, body), 'users')
  const remove = useChange((id: string) => api('DELETE', `/users/${id}`), 'users')
  const close = () => setOpen(undefined)

  const role = ROLES.find((r) => r === params.get('yetki')) ?? ''
  const { rows, roles } = siftUsers(users, { q, role }, locale)
  const part = partOf(rows, page, PAGE)
  const filtered = !!q.trim() || !!role
  // Without a search also the roles that nobody has yet are explained, after the last of the accounts.
  const shown = ROLES.toReversed().filter(
    (r) => part.rows.some((u) => u.role === r) || (!filtered && !roles.get(r) && part.at === part.pages),
  )
  return (
    <div className="max-w-3xl">
      <div className="mb-3 flex flex-wrap items-center justify-between gap-2">
        {(users.length >= MANY || q) && (
          <SearchInput
            value={q}
            onChange={(v) => {
              setQ(v)
              setPage(1)
            }}
            placeholder={t('user_search')}
            className="w-full sm:w-72"
          />
        )}
        <Button className="sm:ml-auto" onClick={() => setAdding(true)}>
          <Plus size={16} />
          {t('add_user')}
        </Button>
      </div>
      {(users.length >= MANY || role) && (
        <Chips label={t('role')} className="mb-6">
          {(['', ...ROLES.toReversed()] as const).map((r) => (
            <Chip
              key={r}
              on={r === role}
              count={r ? (roles.get(r) ?? 0) : [...roles.values()].reduce((a, b) => a + b, 0)}
              onClick={() => {
                change({ yetki: r === role ? '' : r })
                setPage(1)
              }}
            >
              {t(r ? `r_${r}` : 'all')}
            </Chip>
          ))}
        </Chips>
      )}
      <ErrorNote error={update.error} />
      <div ref={box} tabIndex={-1} className="flex scroll-mt-4 flex-col gap-7 pt-1 outline-none">
        {shown.map((r) => (
          <RoleGroup
            key={r}
            role={r}
            users={part.rows.filter((u) => u.role === r)}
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
        {!shown.length && (
          <p role="status" className="py-4 text-ink-2">
            {t('user_none')}
          </p>
        )}
      </div>
      <Pager part={part} list={box} onGo={setPage} />
      {(adding || (open && open.dialog !== 'delete')) && (
        <Typed id="kullanicilar">
          {adding && <AddUser onClose={() => setAdding(false)} />}
          {open?.dialog === 'role' && <ChangeRole user={open.user} onClose={close} />}
          {open?.dialog === 'password' && <ResetPassword user={open.user} onClose={close} />}
        </Typed>
      )}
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
    </div>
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
      <h2 className="font-semibold">{t(`r_${role}`)}</h2>
      <p className="max-w-prose text-[13px] text-ink-2">{t(`r_${role}_p`)}</p>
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
