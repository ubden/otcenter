import { Link } from 'react-router'
import { useI18n } from '../../i18n'
import { cx } from '../../ui/base'
import { useUnsaved } from './draft'
import { addressOf, type Group, type PageId, type SettingsEntry } from './pages'

/** Fetches a page as soon as somebody points at the way to it. A failure shows when it is opened. */
export const ahead = ({ load }: SettingsEntry) => {
  const get = () => void load().catch(() => {})
  return { onPointerEnter: get, onFocus: get }
}

/** All pages beside the open one. A narrow window has the start page instead. */
export function PageList({ groups, at }: { groups: Group[]; at: PageId | undefined }) {
  const { t } = useI18n()
  const unsaved = useUnsaved((s) => s.ids)
  return (
    <nav
      aria-label={t('nav_settings')}
      className="sticky top-6 -mx-3 -my-1 max-h-[calc(100dvh-4rem)] self-start overflow-y-auto px-1 py-1 max-lg:hidden"
    >
      <Entry to="/ayarlar" name={t('set_start')} on={!at} />
      {groups.map(({ title, pages }) => (
        <section key={title} aria-labelledby={`nav-${title}`}>
          <h2 id={`nav-${title}`} className="mt-5 mb-1 px-3 text-[13px] text-ink-3">
            {t(title)}
          </h2>
          <ul className="flex flex-col gap-0.5">
            {pages.map((page) => (
              <li key={page.id}>
                <Entry
                  to={addressOf(page.id)}
                  name={t(page.title)}
                  on={page.id === at}
                  open={unsaved.includes(page.id)}
                  {...ahead(page)}
                />
              </li>
            ))}
          </ul>
        </section>
      ))}
    </nav>
  )
}

function Entry({
  to,
  name,
  on,
  open,
  ...rest
}: {
  to: string
  name: string
  on: boolean
  /** Something was typed there and not saved. */
  open?: boolean
  onPointerEnter?: () => void
  onFocus?: () => void
}) {
  const { t } = useI18n()
  return (
    <Link
      to={to}
      viewTransition
      aria-current={on ? 'page' : undefined}
      className={cx(
        'flex h-8.5 items-center gap-2 rounded-[10px] px-3 transition-colors',
        on ? 'bg-raised font-medium text-ink' : 'text-ink-2 hover:bg-raised hover:text-ink',
      )}
      {...rest}
    >
      <span className="truncate">{name}</span>
      {open && (
        <span className="ml-auto size-2 shrink-0 rounded-full bg-ink" title={t('unsaved')}>
          <span className="sr-only">{t('unsaved')}</span>
        </span>
      )}
    </Link>
  )
}
