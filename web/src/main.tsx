import { QueryClientProvider } from '@tanstack/react-query'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { createBrowserRouter, Navigate, RouterProvider } from 'react-router'
import { queryClient, useAppState } from './api/queries'
import { AuditPage } from './pages/Audit'
import { DevicesPage } from './pages/Devices'
import { DevicePage } from './pages/device/DevicePage'
import { PlaybackPage, ScreenPage } from './pages/device/ScreenPage'
import { VersionPage } from './pages/device/VersionPage'
import { EventsPage } from './pages/Events'
import { Door } from './pages/entry/Door'
import { FactoryPage } from './pages/factory/FactoryPage'
import { LibraryPage } from './pages/Library'
import { Login } from './pages/Login'
import { Overview } from './pages/Overview'
import { SettingsPage } from './pages/Settings'
import { Setup } from './pages/Setup'
import { Shell } from './ui/Shell'
import './prefs'
import './styles.css'

/** Shows setup, login or the program, whichever the server says is due. */
function Gate() {
  const { data } = useAppState()
  if (!data) return <Door />
  if (data.setup_needed) return <Setup />
  if (!data.user) return <Login />
  return <Shell />
}

const router = createBrowserRouter([
  {
    element: <Gate />,
    children: [
      { path: '/', element: <Overview /> },
      { path: '/fabrika', element: <FactoryPage /> },
      { path: '/cihazlar', element: <DevicesPage /> },
      { path: '/cihaz/:id', element: <DevicePage /> },
      { path: '/cihaz/:id/surum/:version', element: <VersionPage /> },
      { path: '/cihaz/:id/ekran', element: <ScreenPage /> },
      { path: '/cihaz/:id/kayit/:session', element: <PlaybackPage /> },
      { path: '/kutuphane', element: <LibraryPage /> },
      { path: '/olaylar', element: <EventsPage /> },
      { path: '/denetim', element: <AuditPage /> },
      { path: '/ayarlar', element: <SettingsPage /> },
      { path: '*', element: <Navigate to="/" replace /> },
    ],
  },
])

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  </StrictMode>,
)
