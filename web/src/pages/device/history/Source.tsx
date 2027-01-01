import { Link } from 'react-router'
import { api } from '../../../api/client'
import { useBackupList, useBackupPolicy, useCan, useChange, useRetry } from '../../../api/queries'
import type { Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { cx, ErrorNote, Heading, Loading, Switch } from '../../../ui/base'
import { timeOfDay } from '../../../ui/clock'
import { useProgramDriver } from './useBackupNow'
import { runSwitch, type Way } from './way'

/** When OTCenter reads the program by itself, or at least looks whether it is still the same. */
export function Schedule({ device, way }: { device: Device; way: Way }) {
  const { t, text, ago } = useI18n()
  const engineer = useCan('engineer')
  const admin = useCan('admin')
  const { data: states, error } = useBackupList()
  const retry = useRetry()
  const policy = useBackupPolicy().data
  const automatic = useChange(
    (on: boolean) => api('PUT', `/devices/${device.id}/automatic`, { automatic: on }),
    'backups',
  )
  // A device that was added a moment ago is not in the list yet; its switch starts on.
  const state = states?.find((s) => s.device_id === device.id)
  const on = state?.automatic ?? true
  const alone = way === 'alone'
  const inRun = runSwitch(useProgramDriver(device))
  const limit =
    way === 'never'
      ? 'program_not_readable'
      : way === 'held'
        ? 'program_held'
        : inRun
          ? 'program_stop_or_run'
          : 'program_needs_stop'
  return (
    <section>
      <Heading>{t(alone ? 'schedule' : 'schedule_watch')}</Heading>
      {!alone && (
        <p className={cx('max-w-prose text-ink-2', state?.is_watched && 'mb-4')}>
          {t(limit, { option: inRun ? text(inRun.label) : '' })}
        </p>
      )}
      {!alone && !state?.is_watched ? null : !states ? (
        error ? (
          <ErrorNote error={error} onRetry={retry} />
        ) : (
          <Loading className="px-0 py-3 sm:px-0" />
        )
      ) : (
        <div className="border-y border-line py-3">
          <Switch
            label={t(alone ? 'backup_automatic' : 'watch_automatic')}
            on={on}
            disabled={!engineer}
            busy={automatic.isPending}
            onChange={(next) => automatic.mutate(next)}
          />
          {policy && (
            <p className="mt-1.5 max-w-prose text-[13px] text-ink-2">
              {!policy.enabled
                ? t('schedule_off')
                : on
                  ? t(alone ? 'schedule_p' : 'watch_automatic_p', {
                      time: timeOfDay(policy.daily_at),
                      n: policy.check_minutes,
                    })
                  : t(alone ? 'schedule_only_hand' : 'watch_automatic_off')}
              {!alone && on && state?.checked_at && ` ${t('looked', { t: ago(state.checked_at) })}.`}
              {admin && on && (
                <Link to="/ayarlar/yedekleme" className="ml-1.5 font-medium text-accent hover:underline">
                  {t('nav_settings')}
                </Link>
              )}
            </p>
          )}
          {!engineer && <p className="mt-1.5 text-[13px] text-ink-3">{t('schedule_engineer')}</p>}
          <ErrorNote error={automatic.error} />
        </div>
      )}
    </section>
  )
}
