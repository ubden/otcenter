import { useCopies } from '../../api/copies'
import { useAppState, useBackupPolicy, useScreenPolicy } from '../../api/queries'
import type { BackupPolicy, ScreenPolicy } from '../../api/types'
import { useI18n } from '../../i18n'
import { CopyButton, cx, Heading, Input, Switch } from '../../ui/base'
import { timeOfDay } from '../../ui/clock'
import { DraftForm, Ready, Setting } from './parts'
import { useRules } from './useRules'

export const Backups = () => <Ready query={useBackupPolicy()}>{(p) => <BackupRules saved={p} />}</Ready>
export const Screens = () => <Ready query={useScreenPolicy()}>{(p) => <ScreenRules saved={p} />}</Ready>

function BackupRules({ saved }: { saved: BackupPolicy }) {
  const { t } = useI18n()
  const storage = useAppState().data?.storage
  const { draft, change, flip, form } = useRules('yedekleme', '/backups/policy', 'backup-policy', saved)
  return (
    <div className="flex flex-col gap-10">
      <Day on={saved.enabled} daily={draft.daily_at} every={draft.check_minutes} />
      <DraftForm {...form}>
        <Switch
          label={t('policy_enabled')}
          hint={t(saved.enabled ? 'policy_enabled_hint' : 'policy_disabled_hint')}
          on={saved.enabled}
          busy={flip.isPending}
          onChange={(enabled) => flip.mutate({ ...saved, enabled })}
        />
        <Setting label={t('policy_daily')} hint={t('policy_daily_hint')}>
          {(links) => (
            <Input
              {...links}
              type="time"
              required
              disabled={!saved.enabled}
              className="w-32 tabular-nums"
              value={timeOfDay(draft.daily_at)}
              onChange={(e) => {
                const [h, m] = e.target.value.split(':').map(Number)
                if (h !== undefined && m !== undefined) change({ daily_at: h * 60 + m })
              }}
            />
          )}
        </Setting>
        <Setting label={t('policy_check')} hint={t('policy_check_hint')}>
          {(links) => (
            <Input
              {...links}
              type="number"
              min={1}
              max={1440}
              required
              disabled={!saved.enabled}
              className="w-32 tabular-nums"
              value={draft.check_minutes || ''}
              onChange={(e) => change({ check_minutes: Number(e.target.value) })}
            />
          )}
        </Setting>
      </DraftForm>
      {storage && (
        <section>
          <Heading>{t('storage_folder')}</Heading>
          <div className="flex flex-wrap items-center gap-x-4 gap-y-2">
            <p className="min-w-0 font-mono text-[13px] [overflow-wrap:anywhere]">{storage}</p>
            <CopyButton text={storage} />
          </div>
        </section>
      )}
    </div>
  )
}

const DAY = 24 * 60

/**
 * The day of the server: every look for a changed program, the daily backup and the second copies.
 * It follows what is typed below. The rows say the same in words, so a screen reader passes by.
 */
function Day({ on, daily, every }: { on: boolean; daily: number; every: number }) {
  const { t } = useI18n()
  const copies = useCopies().data?.filter((c) => c.enabled) ?? []
  const times = [...new Set(copies.map((c) => c.daily_at))]
  return (
    <figure aria-hidden="true" className="max-w-3xl select-none">
      <div className={cx('relative', times.length ? 'h-21' : 'h-15')}>
        <At at={daily} className="top-0 font-medium">
          {timeOfDay(daily)} {t('day_backup')}
        </At>
        <span
          className={cx(
            'absolute inset-x-0 top-9 h-3',
            on ? 'border-b-2 border-ink-3' : 'dashed-line top-[2.9rem] h-0.5 text-line-strong',
          )}
          style={
            on && every >= 1
              ? {
                  backgroundImage: 'linear-gradient(90deg, var(--line-strong) 1px, transparent 1px)',
                  backgroundSize: `${(every / DAY) * 100}% 100%`,
                }
              : undefined
          }
        />
        <Dot at={daily} className={on ? 'bg-ink' : 'border-2 border-line-strong bg-sheet'} />
        {times.map((at) => (
          <Dot key={at} at={at} className="border-2 border-ink bg-sheet" />
        ))}
        {times.slice(0, 1).map((at) => (
          <At key={at} at={at} className="top-15 text-ink-2">
            {timeOfDay(at)} {t('day_copy')}
          </At>
        ))}
      </div>
      <div className="flex justify-between text-xs text-ink-3 tabular-nums">
        {[0, 6, 12, 18, 24].map((h) => (
          <span key={h}>{timeOfDay(h * 60)}</span>
        ))}
      </div>
    </figure>
  )
}

/** A text over its time that never leaves the day at either end. */
function At({ at, className, children }: { at: number; className: string; children: React.ReactNode }) {
  const share = (at / DAY) * 100
  return (
    <span
      className={cx('absolute text-[13px] whitespace-nowrap tabular-nums', className)}
      style={{ left: `${share}%`, transform: `translateX(-${share}%)` }}
    >
      {children}
    </span>
  )
}

const Dot = ({ at, className }: { at: number; className: string }) => (
  <span
    className={cx(
      'absolute top-[2.95rem] size-3.5 -translate-1/2 rounded-full transition-[left] duration-200',
      className,
    )}
    style={{ left: `${(at / DAY) * 100}%` }}
  />
)

function ScreenRules({ saved }: { saved: ScreenPolicy }) {
  const { t } = useI18n()
  const { draft, change, flip, form } = useRules('ekranlar', '/screens/policy', 'screen-policy', saved)
  return (
    <DraftForm {...form}>
      <Switch
        label={t('screens_record')}
        hint={t('screens_record_hint')}
        on={saved.record}
        busy={flip.isPending}
        onChange={(record) => flip.mutate({ ...saved, record })}
      />
      <Setting label={t('screens_keep')} hint={t('screens_keep_hint')}>
        {(links) => (
          <Input
            {...links}
            type="number"
            min={1}
            max={3650}
            required
            className="w-32 tabular-nums"
            value={draft.keep_days || ''}
            onChange={(e) => change({ keep_days: Number(e.target.value) })}
          />
        )}
      </Setting>
      <Setting label={t('screens_idle')} hint={t('screens_idle_hint')}>
        {(links) => (
          <Input
            {...links}
            type="number"
            min={1}
            max={480}
            required
            className="w-32 tabular-nums"
            value={draft.idle_minutes || ''}
            onChange={(e) => change({ idle_minutes: Number(e.target.value) })}
          />
        )}
      </Setting>
    </DraftForm>
  )
}
