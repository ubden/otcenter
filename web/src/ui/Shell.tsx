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
import { queryClient, useAppState, useCan, useDevices, useStatuses } from '../api/queries'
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
    <div className="flex h-full flex-col bg-bg md:flex-row">
      <div className="flex items-center justify-between border-b border-line bg-sheet px-3 py-2 md:hidden">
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
          'w-full shrink-0 flex-col px-3 pb-3 max-md:border-b max-md:border-line max-md:bg-sheet md:flex md:w-58',
          menu ? 'flex' : 'hidden',
        )}
      >
        <div className="hidden px-2.5 pt-6 pb-5 md:block">
          <Wordmark />
        </div>
        <button
          type="button"
          onClick={() => setSearching(true)}
          className="mb-4 hidden h-9 items-center gap-2.5 rounded-[10px] bg-ink/5 px-2.5 text-[13px] text-ink-2 transition-colors hover:bg-ink/9 md:flex"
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
                viewTransition
                end={to === '/'}
                className={({ isActive }) =>
                  cx(
                    'flex h-9.5 items-center gap-3 rounded-[10px] px-2.5 font-medium transition-colors',
                    isActive ? 'bg-panel text-ink shadow-panel' : 'text-ink-2 hover:bg-ink/5 hover:text-ink',
                  )
                }
              >
                <Icon size={17} strokeWidth={1.8} />
                {t(key)}
                {!!count && (
                  <span className="ml-auto min-w-5 rounded-full bg-fault px-1.5 text-center text-xs leading-5 font-semibold text-white tabular-nums dark:text-[#2a0b09]">
                    {count}
                  </span>
                )}
              </NavLink>
            </li>
          ))}
        </ul>
        <div className="mt-auto flex items-center gap-2.5 px-1 max-md:mt-3">
          <span
            aria-hidden="true"
            className="grid size-9 shrink-0 place-items-center rounded-full bg-ink text-[13px] font-semibold text-sheet"
          >
            {initials(user?.name ?? '')}
          </span>
          <div className="min-w-0 flex-1 leading-tight">
            <p className="truncate font-medium">{user?.name}</p>
            <p className="text-[13px] text-ink-3">{user && t(`r_${user.role}`)}</p>
          </div>
          <IconButton label={t('logout')} onClick={logout}>
            <LogOut size={17} />
          </IconButton>
        </div>
      </nav>
      <main className="relative min-h-0 min-w-0 flex-1 overflow-y-auto bg-sheet md:my-2 md:mr-2 md:rounded-[20px] md:shadow-panel">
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

const initials = (name: string) =>
  name
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((x) => x[0]?.toLocaleUpperCase('tr'))
    .join('')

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
    <header className="flex flex-wrap items-center gap-x-4 gap-y-2 px-5 pt-7 pb-5 sm:px-8">
      <div className="min-w-0 flex-1">
        <h1 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">{title}</h1>
        {sub && <div className="text-ink-2">{sub}</div>}
      </div>
      {children}
    </header>
  )
}
