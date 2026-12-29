import {
  Bell,
  Factory,
  LayoutDashboard,
  Library,
  LogOut,
  type LucideIcon,
  Menu as MenuIcon,
  ScrollText,
  Search,
  Server,
  Settings,
} from 'lucide-react'
import { useEffect, useState } from 'react'
import { NavLink, Outlet, useLocation } from 'react-router'
import { api } from '../api/client'
import { useLive } from '../api/live'
import { queryClient, useAppState, useAreas, useCan, useDevices, useStatuses } from '../api/queries'
import { type Key, useI18n } from '../i18n'
import { cx, IconButton } from './base'
import { shown } from './device'
import { Palette } from './Palette'
import { Toasts } from './Toasts'

export function Wordmark({ className }: { className?: string }) {
  return (
    <span className={cx('inline-flex items-center gap-2 text-[17px] font-semibold tracking-tight', className)}>
      <img src="/icon.svg" alt="" width={24} height={24} />
      OTCenter
    </span>
  )
}

export function Shell() {
  const { t } = useI18n()
  const connected = useLive()
  const admin = useCan('admin')
  const user = useAppState().data?.user
  const plant = useAreas().data?.find((a) => !a.parent_id)
  const devices = useDevices().data ?? []
  const statuses = useStatuses()
  const troubled = devices.filter((d) => ['fault', 'offline'].includes(shown(d, statuses.get(d.id)))).length
  const [searching, setSearching] = useState(false)
  const [menu, setMenu] = useState(false)
  const { pathname } = useLocation()

  useEffect(() => setMenu(false), [pathname])
  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
        e.preventDefault()
        setSearching(true)
      }
    }
    addEventListener('keydown', onKey)
    return () => removeEventListener('keydown', onKey)
  }, [])

  const items: [string, Key, LucideIcon, number?][] = [
    ['/', 'nav_overview', LayoutDashboard, troubled],
    ['/fabrika', 'nav_factory', Factory],
    ['/cihazlar', 'nav_devices', Server],
    ['/kutuphane', 'nav_library', Library],
    ['/olaylar', 'nav_events', Bell],
    ...(admin ? ([['/denetim', 'nav_audit', ScrollText]] as [string, Key, LucideIcon][]) : []),
    ['/ayarlar', 'nav_settings', Settings],
  ]

  const logout = async () => {
    await api('POST', '/auth/logout')
    queryClient.clear()
  }

  return (
    <div className="flex h-full flex-col md:flex-row">
      <div className="flex items-center justify-between border-b border-line bg-panel px-3 py-2 md:hidden">
        <Wordmark />
        <div className="flex">
          <IconButton label={t('search')} onClick={() => setSearching(true)}>
            <Search size={18} />
          </IconButton>
          <IconButton label="Menü" aria-expanded={menu} onClick={() => setMenu(!menu)}>
            <MenuIcon size={18} />
          </IconButton>
        </div>
      </div>
      <nav
        className={cx(
          'w-full shrink-0 flex-col border-line bg-panel px-2.5 pb-3 max-md:border-b md:flex md:w-52 md:border-r',
          menu ? 'flex' : 'hidden',
        )}
      >
        <div className="hidden px-2 pt-4 pb-3 md:block">
          <Wordmark />
          <p className="mt-1.5 truncate text-[13px] text-ink-3">{plant?.name}</p>
        </div>
        <button
          type="button"
          onClick={() => setSearching(true)}
          className="mb-3 hidden h-8 items-center gap-2 rounded-md border border-line bg-raised px-2 text-[13px] text-ink-3 hover:border-line-strong md:flex"
        >
          <Search size={15} />
          {t('search')}
          <kbd className="ml-auto font-mono text-[11px]">Ctrl K</kbd>
        </button>
        <ul className="flex flex-col gap-0.5">
          {items.map(([to, key, Icon, count]) => (
            <li key={to}>
              <NavLink
                to={to}
                end={to === '/'}
                className={({ isActive }) =>
                  cx(
                    'flex h-9 items-center gap-2.5 rounded-md px-2.5 font-medium',
                    isActive ? 'bg-accent-soft text-ink' : 'text-ink-2 hover:bg-raised hover:text-ink',
                  )
                }
              >
                <Icon size={17} strokeWidth={1.8} />
                {t(key)}
                {!!count && (
                  <span className="ml-auto rounded bg-fault px-1.5 text-xs leading-5 font-semibold text-white tabular-nums dark:text-[#2a0b09]">
                    {count}
                  </span>
                )}
              </NavLink>
            </li>
          ))}
        </ul>
        <div className="mt-auto flex items-center gap-2 border-t border-line pt-3 pl-2 max-md:mt-3">
          <div className="min-w-0 flex-1 leading-tight">
            <p className="truncate font-medium">{user?.name}</p>
            <p className="text-[13px] text-ink-3">{user && t(`r_${user.role}`)}</p>
          </div>
          <IconButton label={t('logout')} onClick={logout}>
            <LogOut size={17} />
          </IconButton>
        </div>
      </nav>
      <main className="relative min-h-0 min-w-0 flex-1 overflow-y-auto">
        {!connected && (
          <p
            role="status"
            className="sticky top-0 z-20 bg-offline-soft px-5 py-1.5 text-[13px] font-medium text-offline"
          >
            {t('server_lost')}
          </p>
        )}
        <Outlet />
      </main>
      {searching && <Palette onClose={() => setSearching(false)} />}
      <Toasts />
    </div>
  )
}

/** Title row of a page. */
export function PageHead({
  title,
  sub,
  children,
}: {
  title: string
  sub?: React.ReactNode
  children?: React.ReactNode
}) {
  return (
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 pt-5 pb-4">
      <div className="min-w-0 flex-1">
        <h1 className="text-xl font-semibold tracking-tight">{title}</h1>
        {sub && <div className="text-ink-2">{sub}</div>}
      </div>
      {children}
    </header>
  )
}
