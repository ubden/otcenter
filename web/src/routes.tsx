import type { ComponentType } from 'react'
import type { RouteObject } from 'react-router'
import { Anew } from './pages/settings/Boundary'
import { Loading } from './ui/base'

type Load = () => Promise<ComponentType>

/** Each page is a file of its own: the first one shows sooner when the others are not needed for it. */
const PAGES: [path: string, load: Load][] = [
  ['/', () => import('./pages/Overview').then((m) => m.Overview)],
  ['/fabrika', () => import('./pages/factory/FactoryPage').then((m) => m.FactoryPage)],
  ['/cihazlar', () => import('./pages/Devices').then((m) => m.DevicesPage)],
  ['/cihaz/:id', () => import('./pages/device/DevicePage').then((m) => m.DevicePage)],
  ['/cihaz/:id/surum/:version', () => import('./pages/device/VersionPage').then((m) => m.VersionPage)],
  ['/cihaz/:id/veri/:file', () => import('./pages/device/data/FilePage').then((m) => m.FilePage)],
  ['/cihaz/:id/ekran', () => import('./pages/device/ScreenPage').then((m) => m.ScreenPage)],
  ['/cihaz/:id/kayit/:session', () => import('./pages/device/ScreenPage').then((m) => m.PlaybackPage)],
  ['/kutuphane', () => import('./pages/Library').then((m) => m.LibraryPage)],
  ['/olaylar', () => import('./pages/Events').then((m) => m.EventsPage)],
  ['/denetim', () => import('./pages/Audit').then((m) => m.AuditPage)],
  ['/ayarlar/:page?', () => import('./pages/Settings').then((m) => m.SettingsPage)],
]

export const pages: RouteObject[] = PAGES.map(([path, load]) => ({
  path,
  // The router stays on the page that is open until the next one is here.
  lazy: async () => ({ Component: await load() }),
  HydrateFallback: Loading,
  ErrorBoundary: Failed,
}))

function Failed() {
  return (
    <div className="px-5 pt-7 sm:px-8">
      <Anew />
    </div>
  )
}

/**
 * Fetches the other pages while nothing else is going on, one after the other. They open at
 * once then, also in a window that stays open while the server gets another version.
 */
export async function fetchAhead() {
  for (const [, load] of PAGES) await load().catch(() => {})
}
