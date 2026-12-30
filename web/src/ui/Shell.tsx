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
  X,
} from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { matchPath, NavLink, Outlet, useLocation } from 'react-router'
import { api } from '../api/client'
import { useLive } from '../api/live'
import { queryClient, useAppState, useCan, useDevices, useLostWays, useStatuses } from '../api/queries'
import { type Key, useI18n } from '../i18n'
import { NewVersion } from '../pages/settings/NewVersion'
import { UpdateMark } from '../pages/settings/UpdateMark'
import { troubles as troublesOf } from './attention'
import { Button, cx, IconButton } from './base'
import { Palette } from './Palette'
import { usePageScroll } from './scroll'
import { Toasts } from './Toasts'

export function Wordmark({ className }: { className?: string }) {
  return (
    <span className={cx('inline-flex items-center gap-2 text-[17px] font-semibold tracking-tight', className)}>
      <img src={`${import.meta.env.BASE_URL}icon.svg`} alt="" width={24} height={24} />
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
  const troubles = troublesOf(devices, statuses, useLostWays().data)
  const [searching, setSearching] = useState(false)
  const [menu, setMenu] = useState(false)
  const { pathname } = useLocation()
  const page = usePageScroll()
  const opener = useRef<HTMLButtonElement>(null)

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

  const items: [string, Key, LucideIcon][] = [
    ['/', 'nav_overview', LayoutDashboard],
    ['/fabrika', 'nav_factory', Factory],
    ['/cihazlar', 'nav_devices', Server],
    ['/kutuphane', 'nav_library', Library],
    ['/olaylar', 'nav_events', Bell],
    ...(admin ? ([['/denetim', 'nav_audit', ScrollText]] as [string, Key, LucideIcon][]) : []),
    ['/ayarlar', 'nav_settings', Settings],
  ]

  const here = matchPath('/cihaz/:id/*', pathname)?.params.id
  const title = here
    ? devices.find((d) => d.id === here)?.name
    : items.filter(([to]) => to === pathname || pathname.startsWith(`${to}/`)).map(([, key]) => t(key))[0]
  useEffect(() => {
    // The number is seen even while another tab is open.
    document.title = [troubles.length > 0 && `(${troubles.length})`, title && `${title} ·`, 'OTCenter']
      .filter(Boolean)
      .join(' ')
    // The sign-in page tells nobody which device was open.
    return () => {
      document.title = 'OTCenter'
    }
  }, [title, troubles.length])

  // The link that led here is often gone. The keys for scrolling and Tab then begin in the new page.
  const last = useRef(pathname)
  useEffect(() => {
    if (last.current === pathname) return
    last.current = pathname
    setMenu(false)
    const at = document.activeElement
    if (at === document.body || menu) page.current?.focus({ preventScroll: true })
  }, [pathname, menu, page])

  const logout = async () => {
    await api('POST', '/auth/logout')
    // Who is signed in is asked again, not forgotten: the way to the sign-in page hangs on that answer.
    await queryClient.invalidateQueries({ queryKey: ['state'] })
    queryClient.removeQueries({ predicate: (q) => q.queryKey[0] !== 'state' })
  }

  return (
    <div className="flex h-full flex-col bg-bg md:flex-row">
      <Button
        className="fixed top-3 left-3 z-50 not-focus:sr-only"
        onClick={() => page.current?.focus({ preventScroll: true })}
      >
        {t('skip')}
      </Button>
      <div className="flex items-center justify-between border-b border-line bg-sheet px-3 py-2 md:hidden">
        <Wordmark />
        <div className="flex">
          <IconButton label={t('search')} onClick={() => setSearching(true)}>
            <Search size={18} />
          </IconButton>
          <IconButton ref={opener} label={t('nav_menu')} aria-expanded={menu} onClick={() => setMenu(!menu)}>
            {menu ? <X size={18} /> : <MenuIcon size={18} />}
          </IconButton>
        </div>
      </div>
      <nav
        aria-label={t('nav_menu')}
        onKeyDown={(e) => {
          if (e.key !== 'Escape' || !menu) return
          opener.current?.focus()
          setMenu(false)
        }}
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
          {items.map(([to, key, Icon]) => (
            <li key={to}>
              <NavLink
                to={to}
                viewTransition
                end={to === '/'}
                onClick={() => setMenu(false)}
                className={({ isActive }) =>
                  cx(
                    'flex h-9.5 items-center gap-3 rounded-[10px] px-2.5 font-medium transition-colors',
                    isActive || (here && to === '/cihazlar')
                      ? 'bg-panel text-ink shadow-panel'
                      : 'text-ink-2 hover:bg-ink/5 hover:text-ink',
                  )
                }
              >
                <Icon size={17} strokeWidth={1.8} />
                {t(key)}
                {to === '/' && troubles.length > 0 && (
                  <span
                    className={cx(
                      'ml-auto min-w-5 rounded-full px-1.5 text-center text-xs leading-5 font-semibold text-white tabular-nums dark:text-[#2a0b09]',
                      troubles.every((c) => c === 'warning' || c === 'told') ? 'bg-warn' : 'bg-fault',
                    )}
                  >
                    <span aria-hidden="true">{troubles.length}</span>
                    <span className="sr-only">{t('attention_n', { n: troubles.length })}</span>
                  </span>
                )}
                {to === '/ayarlar' && <UpdateMark />}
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
            <p className="text-[13px] text-ink-2">{user && t(`r_${user.role}`)}</p>
          </div>
          <IconButton label={t('logout')} onClick={logout}>
            <LogOut size={17} />
          </IconButton>
        </div>
      </nav>
      <main
        ref={page}
        tabIndex={-1}
        aria-label={title}
        className="relative outline-none min-h-0 min-w-0 flex-1 overflow-y-auto bg-sheet md:my-2 md:mr-2 md:rounded-[20px] md:shadow-panel"
      >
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
      <NewVersion />
    </div>
  )
}

export const initials = (name: string) =>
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
