import type { UseMutationResult } from '@tanstack/react-query'
import { ChevronDown, ExternalLink, Hand, Monitor, Play, RefreshCw, Settings2 } from 'lucide-react'
import { type ReactNode, useRef, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../api/client'
import { type Entry, useCan, useChange, useScreen } from '../../api/queries'
import type { Device, DeviceScreen, ScreenCheck, ScreenInput } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, buttonLook, ErrorNote, Heading, Loading } from '../../ui/base'
import { Mark } from '../../ui/device'
import { LiveDrawing } from '../../ui/LiveDrawing'
import { Chain } from './screen/Chain'
import { isOpen, LEVEL, pictureSize } from './screen/findings'
import { Guide, hasGuide } from './screen/Guide'
import { Now, Past } from './screen/Sessions'
import { type FirstField, inputOf, SettingsForm, VNC_PORT } from './screen/SettingsForm'

/** Devices with a screen of their own, or for which the library knows a way to look inside. */
export const hasScreen = (entry: Entry | undefined) =>
  !!entry && (entry.family.class === 'hmi' || entry.family.class === 'ipc' || !!entry.family.screen)

export function ScreenTab({ device, entry }: { device: Device; entry: Entry | undefined }) {
  const { t, text } = useI18n()
  const { data, error, refetch } = useScreen(device.id)
  const operator = useCan('operator')
  const [editing, setEditing] = useState<FirstField>()
  const top = useRef<HTMLDivElement>(null)
  const check = useChange(() => api<ScreenCheck>('POST', `/devices/${device.id}/screen/check`), 'screen')
  if (!data) return error ? <ErrorNote error={error} onRetry={() => refetch()} /> : <Loading className="px-0 sm:px-0" />

  const access = entry?.family.screen
  const vnc = data.settings.method === 'vnc'
  const open = vnc && isOpen(data.check)
  const guide = access && hasGuide(access, text) && (
    <Guide
      access={access}
      memory={device.id}
      end={
        vnc &&
        operator &&
        access.setup.length > 0 && (
          <>
            <Button
              variant="primary"
              busy={check.isPending}
              // The answer appears at the top of the page, as a wire that closes.
              onClick={() =>
                check.mutate(undefined, { onSettled: () => top.current?.scrollIntoView({ block: 'center' }) })
              }
            >
              <RefreshCw size={16} className={check.isPending ? 'animate-spin' : ''} />
              {t(check.isPending ? 'screen_checking' : 'screen_check_again')}
            </Button>
            <p className="mt-2 text-[13px] text-ink-3">{t('screen_check_again_p')}</p>
          </>
        )
      }
    />
  )
  return (
    <>
      <div ref={top}>
        <Reach
          device={device}
          entry={entry}
          data={data}
          check={check}
          guided={!!access?.setup.length}
          onEdit={setEditing}
        />
      </div>
      <div className="mt-14 grid items-start gap-x-14 gap-y-12 xl:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]">
        {guide && (
          <section id="adimlar" className="min-w-0 scroll-mt-6">
            {open ? (
              <details className="group">
                <summary className="flex list-none items-center gap-2 text-lg font-semibold [&::-webkit-details-marker]:hidden">
                  {t('screen_guide')}
                  <ChevronDown
                    size={18}
                    aria-hidden="true"
                    className="text-ink-3 transition-transform group-open:rotate-180"
                  />
                </summary>
                <p className="mt-1 mb-6 text-ink-2">{t('screen_guide_done')}</p>
                {guide}
              </details>
            ) : (
              <>
                <Heading>{t(access.method === 'web' ? 'screen_guide_web' : 'screen_guide')}</Heading>
                {guide}
              </>
            )}
          </section>
        )}
        <div className="flex min-w-0 flex-col gap-12">
          <Now device={device} seats={data.seats} />
          <Past device={device} list={data.sessions} />
        </div>
      </div>
      {editing && (
        <SettingsForm
          device={device}
          model={entry?.model}
          own={data.own}
          settings={data.settings}
          first={editing}
          onClose={() => setEditing(undefined)}
        />
      )}
    </>
  )
}

/** Whether the picture can be had now, the one thing to do next, and the panel as the door to it. */
function Reach({
  device,
  entry,
  data,
  check,
  guided,
  onEdit,
}: {
  device: Device
  entry: Entry | undefined
  data: DeviceScreen
  check: UseMutationResult<ScreenCheck, Error, unknown>
  /** There are steps for this family further down the page. */
  guided: boolean
  onEdit: (first: FirstField) => void
}) {
  const { t, ago } = useI18n()
  const operator = useCan('operator')
  const engineer = useCan('engineer')
  const s = data.settings
  const host = s.host || device.host
  const port = s.port ?? VNC_PORT
  const vnc = s.method === 'vnc'
  const found = data.check
  const open = isOpen(found)
  const live = `/cihaz/${device.id}/ekran`
  const move = useChange(
    (to: number) => api('PUT', `/devices/${device.id}/screen`, { ...inputOf(s), port: to } satisfies ScreenInput),
    'screen',
  )

  const settings = (
    <Button onClick={() => onEdit('method')}>
      <Settings2 size={16} />
      {t('screen_settings')}
    </Button>
  )
  const repair = (label: string, first: FirstField) => (
    <Button variant="primary" onClick={() => onEdit(first)}>
      {label}
    </Button>
  )
  const look = (primary: boolean) => (
    <Button variant={primary ? 'primary' : 'plain'} busy={check.isPending} onClick={() => check.mutate(undefined)}>
      <RefreshCw size={16} className={check.isPending ? 'animate-spin' : ''} />
      {t(check.isPending ? 'screen_checking' : found ? 'screen_check_again' : 'screen_check')}
    </Button>
  )
  const watch = (primary: boolean) => (
    <Link to={live} viewTransition className={buttonLook(primary ? 'primary' : 'plain')}>
      <Monitor size={16} />
      {t('screen_watch')}
    </Link>
  )

  /** The first is the way on; what follows is there for those who know better. */
  const next = (): ReactNode => {
    if (!vnc) {
      const page = s.url || (host && `http://${host}/`)
      return (
        <>
          {s.method === 'web' && page && (
            <a href={page} target="_blank" rel="noreferrer" className={buttonLook('primary')}>
              <ExternalLink size={16} />
              {t('screen_open_page')}
            </a>
          )}
          {engineer && settings}
        </>
      )
    }
    if (open)
      return (
        <>
          {watch(true)}
          {operator && (
            <Link to={`${live}?kontrol=1`} viewTransition className={buttonLook()}>
              <Hand size={16} />
              {t('screen_take')}
            </Link>
          )}
          {operator && look(false)}
          {engineer && settings}
        </>
      )
    const finding = found?.finding
    const fix = engineer
      ? finding === 'password_needed' || finding === 'wrong_password'
        ? repair(t('screen_fix_password'), 'view_password')
        : finding === 'no_address'
          ? repair(t('screen_fix_address'), 'host')
          : finding === 'not_vnc'
            ? repair(t('screen_fix_port'), 'port')
            : finding === 'other_port' &&
              found && (
                <Button
                  variant="primary"
                  busy={move.isPending || check.isPending}
                  onClick={() => move.mutate(found.port, { onSuccess: () => check.mutate(undefined) })}
                >
                  {t('screen_use_port', { port: found.port })}
                </Button>
              )
      : null
    const steps = guided && (finding === 'off' || finding === 'blocked' || finding === 'encrypted')
    return (
      <>
        {fix}
        {steps && (
          <a href="#adimlar" className={buttonLook('primary')}>
            {t('screen_to_steps')}
          </a>
        )}
        {operator && look(!fix && !steps)}
        {/* Whoever may not check still learns how it stands by looking. */}
        {watch(!operator)}
        {engineer && settings}
      </>
    )
  }

  const title = !vnc
    ? t(`screen_${s.method as 'web'}_h`)
    : !found
      ? t('screen_unknown_h')
      : found.finding === 'ready'
        ? t('screen_ready_h')
        : t(`sf_${found.finding}`, { port: found.port })
  const words = !vnc
    ? t(`screen_${s.method === 'vendor_tool' ? 'vendor' : (s.method as 'web')}_p`)
    : !found
      ? t(operator ? 'screen_unknown_p' : 'screen_unknown_viewer_p')
      : found.finding === 'ready'
        ? t('screen_ready_p')
        : t(`sf_${found.finding}_p`, { port: found.port })

  return (
    <>
      <div className="flex flex-col-reverse gap-x-12 gap-y-8 lg:flex-row lg:items-center lg:justify-between">
        <div className="min-w-0 max-w-2xl" aria-live="polite">
          <h2 className="flex gap-3 text-[26px] leading-tight font-[620] tracking-[-0.022em] [font-stretch:112%]">
            {vnc && <Mark c={found ? LEVEL[found.finding] : 'unknown'} size={22} className="mt-[0.28em] -mb-1" />}
            {title}
          </h2>
          <p className="mt-2.5 max-w-prose text-base text-ink-2">{words}</p>
          <div className="mt-6 flex flex-wrap gap-2">{next()}</div>
          <ErrorNote error={check.error ?? move.error} />
          {vnc && (
            <p className="mt-6 text-[13px] text-ink-3" title={found?.detail || undefined}>
              {[
                found && t('checked', { t: ago(found.at) }),
                t('screen_seats_n', { n: s.seats }),
                t(s.has_view_password || s.has_control_password ? 'screen_has_password' : 'screen_no_password'),
              ]
                .filter(Boolean)
                .join(' · ')}
            </p>
          )}
        </div>
        {entry && (
          <div className="shrink-0">
            <LiveDrawing
              model={entry.model}
              fit={{ w: 400, h: 270, max: 2.4 }}
              picture={vnc ? <Door open={open} known={!!found} to={live} size={pictureSize(found)} /> : undefined}
            />
          </div>
        )}
      </div>
      {vnc && (
        <div className="mt-12">
          <Chain check={found} host={host} port={port} model={entry?.model} busy={check.isPending} />
        </div>
      )}
    </>
  )
}

/** The display of the drawn panel. Touching it opens the real one. */
function Door({ open, known, to, size }: { open: boolean; known: boolean; to: string; size: string }) {
  const { t } = useI18n()
  return (
    <Link
      to={to}
      viewTransition
      data-theme="dark"
      data-open={open}
      className="door grid size-full place-items-center text-center text-ink outline-offset-[-6px]"
    >
      <span className="flex flex-col items-center gap-2.5">
        {open ? (
          <span className="door-play grid size-12 place-items-center rounded-full bg-ink text-panel">
            <Play size={20} className="translate-x-px fill-current" />
          </span>
        ) : (
          <Mark c="unknown" size={20} />
        )}
        <span className={open ? 'font-medium' : 'px-2 text-[13px] text-ink-2'}>
          {t(open ? 'look_screen' : known ? 'screen_dark' : 'screen_unseen')}
        </span>
        {size && <span className="-mt-2 text-xs text-ink-3 tabular-nums">{size}</span>}
      </span>
    </Link>
  )
}
