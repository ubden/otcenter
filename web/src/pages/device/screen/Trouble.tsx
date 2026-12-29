import { Eye, Hand, Hourglass, RotateCw } from 'lucide-react'
import type { ReactNode } from 'react'
import { useAppState, useCan } from '../../../api/queries'
import type { Model, ScreenAccess } from '../../../api/types'
import { type Key, useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { Mark, type Shown } from '../../../ui/device'
import { STAGE_ACTION, STAGE_PRIMARY } from '../../../ui/stage'
import { Chain } from './Chain'
import { LEVEL } from './findings'
import { Guide } from './Guide'
import type { Phase } from './usePicture'

/** Reasons the server gives when it closes a session, and how serious they are. */
const CLOSED: Record<number, [Key, Key, Shown]> = {
  4001: ['sc_panel', 'sc_panel_p', 'offline'],
  4002: ['sc_idle', 'sc_idle_p', 'reachable'],
  4003: ['sc_stopped', 'sc_stopped_p', 'warning'],
  4004: ['sc_signed_out', 'sc_signed_out_p', 'warning'],
  4005: ['sc_misuse', 'sc_misuse_p', 'warning'],
}

/** Why there is no picture and what can be done, beside the dark panel. */
export function Trouble({
  phase,
  control,
  host,
  port,
  model,
  access,
  memory,
  onAgain,
  onWatch,
  onSettings,
}: {
  phase: Exclude<Phase, { at: 'open' | 'connecting' }>
  /** The session that ended or could not begin was meant to control. */
  control: boolean
  host: string
  port: number
  model: Model | undefined
  access: ScreenAccess | null | undefined
  memory: string
  onAgain: () => void
  onWatch: () => void
  onSettings: () => void
}) {
  const { t, has } = useI18n()
  const engineer = useCan('engineer')
  const again = (first = true) => (
    // biome-ignore lint/a11y/noAutofocus: the picture that had the focus is gone
    <button type="button" autoFocus={first} className={first ? STAGE_PRIMARY : STAGE_ACTION} onClick={onAgain}>
      <RotateCw size={15} />
      {t(control ? 'screen_again_control' : 'screen_again')}
    </button>
  )

  if (phase.at === 'waiting') return <Queue phase={phase} control={control} onWatch={onWatch} />

  if (phase.at === 'failed') {
    const { check } = phase
    const { finding } = check
    // Trying again before the settings are right leads nowhere, and may lock the panel.
    const fixable = ['no_address', 'other_port', 'not_vnc', 'password_needed', 'wrong_password'].includes(finding)
    return (
      <Words mark={LEVEL[finding]} title={t(`sf_${finding}`, { port: check.port })}>
        {/* A failed connection is never `ready`, the only finding without an explanation. */}
        <p>{t(`sf_${finding as 'off'}_p`, { port: check.port })}</p>
        <Actions>
          {fixable && engineer && (
            // biome-ignore lint/a11y/noAutofocus: the picture that had the focus is gone
            <button type="button" autoFocus className={STAGE_PRIMARY} onClick={onSettings}>
              {t('screen_to_settings')}
            </button>
          )}
          {again(!(fixable && engineer))}
        </Actions>
        {fixable && !engineer && <p className="mt-4 text-[13px] text-ink-3">{t('screen_ask_engineer')}</p>}
        <div className="mt-9">
          <Chain check={check} host={host} port={port} model={model} />
        </div>
        {access && ['off', 'blocked', 'refused', 'encrypted'].includes(finding) && (
          <section className="mt-9 border-t border-ink/12 pt-7">
            <h3 className="mb-5 text-lg font-semibold">{t('screen_guide')}</h3>
            <Guide access={access} memory={memory} />
          </section>
        )}
      </Words>
    )
  }

  const [title, words, mark]: [Key, Key | undefined, Shown] =
    phase.at === 'denied'
      ? [has(`sd_${phase.code}`) ? (`sd_${phase.code}` as Key) : 'sc_lost', undefined, 'warning']
      : (CLOSED[phase.code] ?? ['sc_lost', 'sc_lost_p', 'offline'])
  return (
    <Words mark={mark} title={t(title)}>
      {words && <p>{t(words)}</p>}
      <Actions>
        {again()}
        {control && (
          <button type="button" className={STAGE_ACTION} onClick={onWatch}>
            <Eye size={16} />
            {t('screen_only_watch')}
          </button>
        )}
      </Actions>
    </Words>
  )
}

function Words({ mark, title, children }: { mark: Shown; title: string; children: ReactNode }) {
  return (
    <div className="look-in text-ink-2">
      <h2 className="mb-2.5 flex gap-3 text-2xl leading-tight font-[620] tracking-[-0.02em] text-ink [font-stretch:112%]">
        <Mark c={mark} size={20} className="mt-1" />
        {title}
      </h2>
      {children}
    </div>
  )
}

const Actions = ({ children }: { children: ReactNode }) => <div className="mt-6 flex flex-wrap gap-2">{children}</div>

/** Those at the panel and those in front of us, in the order in which their turn comes. */
function Queue({
  phase,
  control,
  onWatch,
}: {
  phase: Extract<Phase, { at: 'waiting' }>
  control: boolean
  onWatch: () => void
}) {
  const { t } = useI18n()
  const me = useAppState().data?.user?.username
  const active = phase.seats.filter((s) => s.active)
  const queue = phase.seats.filter((s) => !s.active)
  // The newest waiting place under our own name is this one.
  const mine = queue.findLast((s) => s.user === me && s.control === control)
  const blocked = control && active.some((s) => s.control)
  return (
    <Words mark="unknown" title={t('screen_waiting')}>
      <p>
        {t(blocked ? 'screen_waiting_control' : 'screen_waiting_p', {
          names: [...new Set(active.map((s) => s.user))].join(', '),
        })}
      </p>
      <ol className="mt-7 flex flex-col">
        {[...active, ...queue].map((s) => {
          const Icon = !s.active ? Hourglass : s.control ? Hand : Eye
          return (
            <li
              key={s.id}
              className={cx(
                'flex items-center gap-3 border-t border-ink/12 py-3 last:border-b',
                s === mine && 'font-semibold text-ink',
              )}
            >
              <Icon size={16} aria-hidden="true" className={s.active ? 'text-ink' : 'text-ink-3'} />
              <span className={cx('flex-1', s.active && 'text-ink')}>{s === mine ? t('screen_you') : s.user}</span>
              <span className="text-[13px] font-normal">
                {t(
                  s === mine
                    ? 'screen_you_wait'
                    : s.active
                      ? s.control
                        ? 'screen_controls'
                        : 'screen_watches'
                      : 'screen_waits',
                )}
              </span>
            </li>
          )
        })}
      </ol>
      {blocked && (
        <Actions>
          <button type="button" className={STAGE_ACTION} onClick={onWatch}>
            <Eye size={16} />
            {t('screen_watch_meanwhile')}
          </button>
        </Actions>
      )}
    </Words>
  )
}
