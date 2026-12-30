import { ChevronLeft } from 'lucide-react'
import { Suspense, useEffect, useRef } from 'react'
import { Link, Navigate, useLocation, useParams } from 'react-router'
import { useCan } from '../api/queries'
import { useI18n } from '../i18n'
import { Loading } from '../ui/base'
import { Boundary } from './settings/Boundary'
import { LeaveGuard } from './settings/LeaveGuard'
import { PageList } from './settings/Nav'
import { isPage, movedTo, pageOf, type SettingsEntry } from './settings/pages'
import { Start } from './settings/Start'
import { useTitle } from './settings/title'
import { useGroups } from './settings/useGroups'

/** The settings: a start page with all of them, and one page for each. Only the open one is loaded and asks the server. */
export function SettingsPage() {
  const { page: id } = useParams()
  const { hash } = useLocation()
  const groups = useGroups()
  const old = id ? undefined : movedTo(hash)
  if (old) return <Navigate to={old} replace />
  if (id && !isPage(id)) return <Navigate to="/ayarlar" replace />
  const page = isPage(id) ? pageOf(id) : undefined
  return (
    <>
      <div className="px-5 pt-7 pb-24 sm:px-8 lg:grid lg:grid-cols-[11.5rem_minmax(0,1fr)] lg:gap-x-10 xl:gap-x-14">
        <PageList groups={groups} at={page?.id} />
        <div key={page?.id ?? ''} className="min-w-0 max-w-5xl">
          {page ? <Open page={page} /> : <Overall groups={groups} />}
        </div>
      </div>
      <LeaveGuard />
    </>
  )
}

function Overall({ groups }: { groups: ReturnType<typeof useGroups> }) {
  const { t } = useI18n()
  const admin = useCan('admin')
  return (
    <>
      <Head title={t('nav_settings')} text={t(admin ? 'set_start_p' : 'settings_role')} />
      <Start groups={groups} />
    </>
  )
}

function Open({ page: { title, text, role, Content } }: { page: SettingsEntry }) {
  const { t } = useI18n()
  const allowed = useCan(role ?? 'viewer')
  useTitle(t(title), t('nav_settings'))
  return (
    <>
      <Link
        to="/ayarlar"
        viewTransition
        className="-mt-2 mb-2 -ml-1.5 inline-flex h-8 items-center gap-1 rounded-lg pr-2 text-[13px] font-medium text-ink-2 hover:text-ink lg:hidden"
      >
        <ChevronLeft size={16} />
        {t('nav_settings')}
      </Link>
      <Head title={t(title)} text={t(text)} />
      {allowed ? (
        <Boundary>
          <Suspense fallback={<Loading className="px-0 py-0 sm:px-0" />}>
            <Content />
          </Suspense>
        </Boundary>
      ) : (
        <p className="border-l-2 border-line-strong pl-4 text-ink-2">
          {t('set_denied', { role: t(`r_${role ?? 'admin'}`) })}
        </p>
      )}
    </>
  )
}

/** Whether a page of the settings was shown since this window was loaded. */
let opened = false

function Head({ title, text }: { title: string; text: string }) {
  const heading = useRef<HTMLHeadingElement>(null)
  const { key } = useLocation()
  // The way back to the first page of the window has the same key as its opening.
  const first = useRef(key === 'default' && !opened)
  useEffect(() => {
    opened = true
    // A window that opens here begins at its top. After a click in the main navigation the
    // keyboard stays there, as on every other page.
    const at = document.activeElement
    if (first.current || (at && at !== document.body && !at.closest('main'))) return
    heading.current?.focus({ preventScroll: true })
  }, [])
  return (
    <header className="mb-7">
      <h1
        ref={heading}
        tabIndex={-1}
        className="w-fit rounded-md text-[26px] leading-tight font-[620] tracking-[-0.022em] outline-offset-4 [font-stretch:112%]"
      >
        {title}
      </h1>
      <p className="mt-1 max-w-prose text-ink-2">{text}</p>
    </header>
  )
}
