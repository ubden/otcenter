import { QueryClient, QueryClientProvider } from '@tanstack/react-query'
import { useEffect, useMemo, useRef, useState } from 'react'
import { createBrowserRouter, RouterProvider } from 'react-router'
import { LibraryPage } from '../../pages/Library'
import { wantsShelves } from '../address'
import { Foot } from '../Foot'
import { Header } from '../Header'
import { loadDrivers, loadLibrary } from '../library'
import { cx, EDGE, PRIMARY, TITLE, Wall } from '../ui'
import { useTitle, useWords } from '../words'

/**
 * The library page of the program itself, fed from the files instead of a server. Nobody is
 * signed in here, so it offers nothing that would change a plant.
 */
export function LibrarySite() {
  const w = useWords()
  useTitle(w.head.libraryTitle)
  const [client, setClient] = useState<QueryClient | 'failed'>()
  const [tries, setTries] = useState(0)
  useEffect(() => {
    let left = false
    setClient(undefined)
    prepare().then(
      (ready) => left || setClient(ready),
      () => left || setClient('failed'),
    )
    return () => {
      left = true
    }
  }, [tries])
  const page = useRef<HTMLElement>(null)
  const ready = client instanceof QueryClient
  useEffect(() => {
    if (!ready || !wantsShelves(location.search)) return
    const frame = requestAnimationFrame(() => {
      const tools = page.current?.querySelector('input')?.closest<HTMLElement>('.sticky')
      if (tools) page.current!.scrollTop = tools.offsetTop
    })
    return () => cancelAnimationFrame(frame)
  }, [ready])
  // The address keeps its last slash: the page lies in a folder of its own.
  const router = useMemo(() => createBrowserRouter([{ path: '*', element: <LibraryPage /> }]), [])

  return (
    <div className="site-library flex h-dvh flex-col bg-sheet">
      <a href="#raflar" className="site-skip">
        {w.head.skip}
      </a>
      <Header page="library" />
      <main ref={page} id="raflar" tabIndex={-1} className="relative min-h-0 flex-1 overflow-y-auto outline-none">
        {ready ? (
          <QueryClientProvider client={client}>
            <RouterProvider router={router} />
            <p className="mx-auto max-w-[80ch] px-5 pt-20 pb-14 text-center text-sm text-ink-2 sm:px-8">
              {w.library.evidence}
            </p>
            <Foot />
          </QueryClientProvider>
        ) : (
          <Waiting failed={client === 'failed'} onRetry={() => setTries(tries + 1)} />
        )}
      </main>
    </div>
  )
}

async function prepare() {
  const [vendors, drivers] = await Promise.all([loadLibrary(), loadDrivers()])
  // There is no server to ask, now or later.
  const client = new QueryClient({ defaultOptions: { queries: { enabled: false, staleTime: Infinity, retry: false } } })
  client.setQueryData(['library'], { vendors, problems: [] })
  client.setQueryData(['drivers'], drivers)
  client.setQueryData(['devices'], [])
  return client
}

/** Empty rails where the devices will stand. */
function Waiting({ failed, onRetry }: { failed: boolean; onRetry: () => void }) {
  const w = useWords().library
  return (
    <Wall className="min-h-full">
      <div className={cx(EDGE, 'relative z-2 pt-14 pb-20')} role="status">
        <h1 className={TITLE}>{failed ? w.failed : w.loading}</h1>
        {failed && (
          <>
            <p className="mt-4 text-ink-2">{w.failedHint}</p>
            <button type="button" className={cx(PRIMARY, 'mt-7')} onClick={onRetry}>
              {w.retry}
            </button>
          </>
        )}
        <div aria-hidden="true" className="mt-28 flex flex-col gap-32">
          {[0, 1, 2].map((i) => (
            <span key={i} className="relative block h-7">
              <span className="din-rail site-bleed absolute inset-y-0" />
            </span>
          ))}
        </div>
      </div>
    </Wall>
  )
}
