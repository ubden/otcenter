import { type ComponentType, useRef } from 'react'
import { useAppState, useCan } from '../api/queries'
import type { Role } from '../api/types'
import { type Key, useI18n } from '../i18n'
import { PageHead } from '../ui/Shell'
import { Account } from './settings/Account'
import { Bridges } from './settings/Bridges'
import { Demo } from './settings/Demo'
import { LeaveGuard } from './settings/LeaveGuard'
import { Look } from './settings/Look'
import { SectionNav, useSections } from './settings/Nav'
import { Network } from './settings/Network'
import { Backups, Screens } from './settings/Policies'
import { Recovery } from './settings/Recovery'
import { Users } from './settings/Users'

interface Section {
  /** Its name in the address, and that of its unsaved changes. */
  id: string
  title: Key
  text: Key
  Content: ComponentType
  role?: Role
}

const SECTIONS: Section[] = [
  { id: 'gorunum', title: 'set_look', text: 'set_look_p', Content: Look },
  { id: 'hesap', title: 'set_account', text: 'set_account_p', Content: Account },
  { id: 'yedekleme', title: 'set_backups', text: 'set_backups_p', Content: Backups, role: 'admin' },
  { id: 'ekranlar', title: 'set_screens', text: 'set_screens_p', Content: Screens, role: 'admin' },
  { id: 'ag', title: 'set_network', text: 'network_p', Content: Network, role: 'admin' },
  { id: 'kopruler', title: 'bridges', text: 'bridges_p', Content: Bridges, role: 'admin' },
  { id: 'kullanicilar', title: 'set_users', text: 'set_users_p', Content: Users, role: 'admin' },
  { id: 'kurtarma', title: 'set_recovery', text: 'recovery_new_p', Content: Recovery, role: 'admin' },
  { id: 'demo', title: 'set_demo', text: 'demo_p', Content: Demo, role: 'engineer' },
  { id: 'hakkinda', title: 'set_about', text: 'about_marks', Content: About },
]
const TITLES = new Map(SECTIONS.map(({ id, title }) => [id, title]))

export function SettingsPage() {
  const { t } = useI18n()
  const admin = useCan('admin')
  const engineer = useCan('engineer')
  const box = useRef<HTMLDivElement>(null)
  const sections = SECTIONS.filter(({ role }) => !role || (role === 'admin' ? admin : engineer))
  const { at, go } = useSections(
    box,
    sections.map((s) => s.id),
  )
  return (
    <>
      <PageHead title={t('nav_settings')} sub={!admin && t('settings_role')} />
      <div ref={box} className="gap-x-14 px-5 pb-24 sm:px-8 lg:grid lg:grid-cols-[11rem_minmax(0,1fr)]">
        <SectionNav sections={sections} at={at} onGo={go} />
        <div className="max-w-4xl divide-y divide-line">
          {sections.map(({ id, title, text, Content }) => (
            <section
              key={id}
              id={id}
              aria-labelledby={`${id}-h`}
              className="grid scroll-mt-14 gap-x-12 gap-y-5 py-9 first:pt-6 lg:scroll-mt-0 lg:first:scroll-mt-24 lg:first:pt-0 xl:grid-cols-[15rem_minmax(0,1fr)]"
            >
              <div>
                <h2 id={`${id}-h`} tabIndex={-1} className="text-lg font-semibold">
                  {t(title)}
                </h2>
                <p className="mt-1 max-w-prose text-[13px] text-ink-2">{t(text)}</p>
              </div>
              <div className="min-w-0">
                <Content />
              </div>
            </section>
          ))}
        </div>
      </div>
      <LeaveGuard titles={TITLES} />
    </>
  )
}

function About() {
  const { t } = useI18n()
  return <p>{t('about_p', { version: useAppState().data?.version ?? '' })}</p>
}
