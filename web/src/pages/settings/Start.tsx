import type { UseQueryResult } from '@tanstack/react-query'
import { ChevronRight } from 'lucide-react'
import { Link } from 'react-router'
import { useCopies } from '../../api/copies'
import {
  useAppState,
  useBackupPolicy,
  useBridges,
  useCan,
  useDemo,
  useNetwork,
  useScreenPolicy,
  useUpdate,
  useUsers,
} from '../../api/queries'
import { useI18n } from '../../i18n'
import { usePrefs } from '../../prefs'
import { alarming, type Shown } from '../../ui/attention'
import { cx } from '../../ui/base'
import { Mark, STATE_COLOR } from '../../ui/device'
import { summaryOf } from '../copies/state'
import { ahead } from './Nav'
import {
  aboutNow,
  backupsNow,
  bridgesNow,
  demoNow,
  type Now,
  networkNow,
  recoveryNow,
  screensNow,
  usersNow,
} from './now'
import { addressOf, type Group, type PageId, type SettingsEntry } from './pages'
import { NewerSign } from './UpdateMark'

/** One line about a page. Without a text the answer is still on its way. */
interface Line {
  text?: string
  mark?: Shown
  news?: boolean
}

function useLine<T>(query: UseQueryResult<T>, say: (data: T) => Now): Line {
  const { t } = useI18n()
  if (query.data === undefined) return query.error ? { text: t('now_unknown') } : {}
  const { key, values, mark } = say(query.data)
  return { text: t(key, values), mark }
}

/** What each entry asks for. A person without the right to a page never causes its question. */
const LINES: Record<PageId, () => Line> = {
  gorunum: () => {
    const { t } = useI18n()
    const { theme, lang } = usePrefs()
    return { text: `${t(`now_theme_${theme}`)} · ${lang === 'tr' ? 'Türkçe' : 'English'}` }
  },
  hesap: () => {
    const { t } = useI18n()
    const me = useAppState().data?.user
    return { text: me ? `${me.name} · ${t(`r_${me.role}`)}` : undefined }
  },
  yedekleme: () => useLine(useBackupPolicy(), backupsNow),
  'ikinci-kopya': () => useLine(useCopies(), summaryOf),
  kurtarma: () => useLine(useCopies(), recoveryNow),
  ag: () => useLine(useNetwork(), networkNow),
  kullanicilar: () => useLine(useUsers(), usersNow),
  kopruler: () => {
    const bridges = useBridges()
    return useLine(bridges, (list) => bridgesNow(list, bridges.dataUpdatedAt))
  },
  ekranlar: () => useLine(useScreenPolicy(), screensNow),
  demo: () => useLine(useDemo(), demoNow),
  hakkinda: () => {
    const { t } = useI18n()
    // Only somebody who can install it hears of a newer version here.
    const update = useUpdate(useCan('admin')).data
    const { key, values, mark, news } = aboutNow(useAppState().data?.version ?? '', update)
    return { text: t(key, values), mark, news }
  },
}

/** All pages of the settings in their groups, each with how it stands now. */
export function Start({ groups }: { groups: Group[] }) {
  const { t } = useI18n()
  return (
    <div className="@container">
      <div className="grid gap-x-12 gap-y-9 @3xl:grid-cols-2">
        {groups.map(({ title, pages }) => (
          <section key={title} aria-labelledby={`start-${title}`} className="min-w-0">
            <h2 id={`start-${title}`} className="mb-2 text-lg font-semibold">
              {t(title)}
            </h2>
            <ul className="divide-y divide-line border-y border-line">
              {pages.map((page) => (
                <Entry key={page.id} page={page} />
              ))}
            </ul>
          </section>
        ))}
      </div>
    </div>
  )
}

function Entry({ page }: { page: SettingsEntry }) {
  const { t } = useI18n()
  const { text, mark, news } = LINES[page.id]()
  const wanted = mark && alarming(mark) ? mark : undefined
  return (
    <li>
      <Link
        to={addressOf(page.id)}
        viewTransition
        className="group flex min-h-17 items-center gap-4 py-3 transition-colors hover:bg-raised sm:-mx-3 sm:rounded-xl sm:px-3"
        {...ahead(page)}
      >
        <span
          aria-hidden="true"
          className="grid size-10 shrink-0 place-items-center rounded-xl bg-raised text-ink-2 transition-colors group-hover:bg-panel group-hover:text-ink"
        >
          <page.icon size={19} strokeWidth={1.7} />
        </span>
        <span className="min-w-0 flex-1">
          <span className="block font-medium">{t(page.title)}</span>
          {text === undefined ? (
            <span className="skeleton mt-1.5 block h-3.5 w-40 max-w-full rounded" />
          ) : (
            <span
              className={cx(
                'flex items-start gap-1.5 text-[13px]',
                wanted ? cx('font-medium', STATE_COLOR[wanted]) : news ? 'font-medium' : 'text-ink-2',
              )}
            >
              {wanted && <Mark c={wanted} className="mt-0.5" />}
              {news && <NewerSign className="mt-px" />}
              <span className="min-w-0 [overflow-wrap:anywhere]">{text}</span>
            </span>
          )}
        </span>
        <ChevronRight size={16} className="shrink-0 text-ink-3 transition-transform group-hover:translate-x-0.5" />
      </Link>
    </li>
  )
}
