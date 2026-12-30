import { QueryClientProvider } from '@tanstack/react-query'
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { createBrowserRouter, Navigate, RouterProvider } from 'react-router'
import { queryClient, useAppState } from './api/queries'
import { Door } from './pages/entry/Door'
import { Login } from './pages/Login'
import { Setup } from './pages/Setup'
import { fetchAhead, pages } from './routes'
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
    children: [...pages, { path: '*', element: <Navigate to="/" replace /> }],
  },
])

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <QueryClientProvider client={queryClient}>
      <RouterProvider router={router} />
    </QueryClientProvider>
  </StrictMode>,
)

window.addEventListener('load', () => setTimeout(fetchAhead, 3000))
