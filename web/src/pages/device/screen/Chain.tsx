import { Check, Server } from 'lucide-react'
import type { ReactNode } from 'react'
import type { Model, ScreenCheck } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx } from '../../../ui/base'
import { DeviceArt, Mark, type Shown, STATE_COLOR } from '../../../ui/device'
import { chainOf, isOpen, LEVEL, type LinkName, type LinkState, pictureSize } from './findings'

/**
 * The wire from OTCenter to the picture of a panel, with every place at which it can break.
 * It runs across where there is room and down where there is not.
 */
export function Chain({
  check,
  host,
  port,
  model,
  busy,
}: {
  check: ScreenCheck | null | undefined
  host: string
  /** The port in the settings; a check may have found another one. */
  port: number
  model: Model | undefined
  busy?: boolean
}) {
  const { t } = useI18n()
  const links = chainOf(busy ? null : check)
  const open = !busy && isOpen(check)
  const detail = (link: LinkName, state: LinkState): string => {
    if (state === 'ahead') return ''
    if (link === 'network') return host || t('screen_no_host')
    if (link === 'port') return check?.finding === 'other_port' ? `${port} → ${check.port}` : String(port)
    if (state === 'broken') return ''
    if (link === 'answer') return pictureSize(check)
    if (link === 'security') return t('chain_security_ok')
    return t(state === 'weak' ? 'chain_login_open' : 'chain_login_ok')
  }
  const tone = check ? LEVEL[check.finding] : undefined
  const end: LinkState = open ? 'passed' : 'ahead'
  return (
    <div className="@container">
      <ol
        // A new check is told from the beginning, link by link.
        key={busy ? 'busy' : check?.at}
        aria-label={t('chain_title')}
        aria-busy={busy}
        className="flex flex-col @2xl:flex-row"
      >
        <Stop state="passed" next={links[0]?.state} tone={tone} label="OTCenter">
          <Server size={15} strokeWidth={1.9} />
        </Stop>
        {links.map(({ link, state }, i) => (
          <Stop
            key={link}
            order={i + 1}
            state={state}
            next={links[i + 1]?.state ?? end}
            tone={tone}
            label={t(`chain_${link}`)}
            detail={detail(link, state)}
          >
            <Check size={15} strokeWidth={3} />
          </Stop>
        ))}
        <Stop
          order={links.length + 1}
          state={end}
          label={t('chain_picture')}
          detail={open ? t('chain_picture_ok') : ''}
          drawing={
            <span className={cx('transition-[filter,opacity] duration-500', !open && 'opacity-45 grayscale')}>
              <DeviceArt model={model} fit={{ w: 58, h: 42 }} />
            </span>
          }
        />
      </ol>
    </div>
  )
}

function Stop({
  order = 0,
  state,
  next,
  tone,
  label,
  detail,
  drawing,
  children,
}: {
  order?: number
  state: LinkState
  /** How the wire goes on from here; the last stop has none. */
  next?: LinkState
  tone?: Shown
  label: string
  detail?: string
  /** Stands on the wire instead of a ring. */
  drawing?: ReactNode
  children?: ReactNode
}) {
  const { t } = useI18n()
  const color = tone ? STATE_COLOR[tone] : ''
  const whole = next === 'passed' || next === 'weak'
  return (
    <li
      aria-current={state === 'broken' ? 'step' : undefined}
      className="chain-stop relative flex min-w-0 flex-1 gap-3 pb-5 last:pb-0 @2xl:flex-col @2xl:items-center @2xl:pb-0 @2xl:text-center"
      style={{ '--i': order } as React.CSSProperties}
    >
      {next && (
        <span
          aria-hidden="true"
          className={cx('chain-wire', whole ? 'chain-whole text-ink' : next === 'broken' ? color : 'text-line-strong')}
        />
      )}
      <span className="z-1 grid h-11 w-15 shrink-0 place-items-center">
        {drawing ??
          (state === 'broken' || state === 'weak' ? (
            <span className="chain-ground grid size-9 place-items-center rounded-full">
              <Mark c={state === 'weak' ? 'warning' : (tone ?? 'unknown')} size={24} />
            </span>
          ) : state === 'passed' ? (
            <span className="grid size-7 place-items-center rounded-full bg-ink text-panel">{children}</span>
          ) : (
            <span className="chain-ground size-6 rounded-full border-2 border-dashed border-line-strong" />
          ))}
      </span>
      <span className="min-w-0 self-center @2xl:px-1">
        <span
          className={cx(
            'block font-medium',
            state === 'broken' && color,
            state === 'ahead' && 'font-normal text-ink-3',
          )}
        >
          {label}
        </span>
        <span className="sr-only">{`: ${t(`chain_${state}`)}. `}</span>
        {detail && <span className="block text-[13px] break-words text-ink-3 tabular-nums">{detail}</span>}
      </span>
    </li>
  )
}
