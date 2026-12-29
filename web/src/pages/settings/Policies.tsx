import { api } from '../../api/client'
import { useAppState, useBackupPolicy, useChange, useScreenPolicy } from '../../api/queries'
import type { BackupPolicy, ScreenPolicy } from '../../api/types'
import { useI18n } from '../../i18n'
import { CopyButton, ErrorNote, Field, Input, Switch } from '../../ui/base'
import { timeOfDay } from '../../ui/clock'
import { useToasts } from '../../ui/Toasts'
import { useDraft } from './draft'
import { DraftForm, Ready } from './parts'

export const Backups = () => <Ready query={useBackupPolicy()}>{(p) => <BackupRules saved={p} />}</Ready>
export const Screens = () => <Ready query={useScreenPolicy()}>{(p) => <ScreenRules saved={p} />}</Ready>

/** The rules are always sent as a whole: a switch sends the saved ones, the form its draft. */
function useRules<T extends object>(id: string, path: string, key: string, saved: T) {
  const { t } = useI18n()
  const toast = useToasts((s) => s.show)
  const form = useDraft(id, saved)
  const save = useChange((p: T) => api('PUT', path, p), key)
  const flip = useChange((p: T) => api('PUT', path, p), key)
  return {
    ...form,
    flip,
    form: {
      changed: form.changed,
      busy: save.isPending,
      error: save.error,
      onReset: () => {
        form.reset()
        save.reset()
      },
      onSave: () =>
        save.mutate(form.draft, {
          onSuccess: () => {
            form.reset()
            toast({ text: t('saved') })
          },
        }),
    },
  }
}

function BackupRules({ saved }: { saved: BackupPolicy }) {
  const { t } = useI18n()
  const storage = useAppState().data?.storage
  const { draft, change, flip, form } = useRules('yedekleme', '/backups/policy', 'backup-policy', saved)
  return (
    <div className="flex flex-col gap-6">
      <Switch
        label={t('policy_enabled')}
        hint={t(saved.enabled ? 'policy_enabled_hint' : 'policy_disabled_hint')}
        on={saved.enabled}
        busy={flip.isPending}
        onChange={(enabled) => flip.mutate({ ...saved, enabled })}
      />
      <ErrorNote error={flip.error} />
      <DraftForm {...form}>
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t('policy_daily')} hint={t('policy_daily_hint')}>
            <Input
              type="time"
              required
              disabled={!saved.enabled}
              value={timeOfDay(draft.daily_at)}
              onChange={(e) => {
                const [h, m] = e.target.value.split(':').map(Number)
                if (h !== undefined && m !== undefined) change({ daily_at: h * 60 + m })
              }}
            />
          </Field>
          <Field label={t('policy_check')} hint={t('policy_check_hint')}>
            <Input
              type="number"
              min={1}
              max={1440}
              required
              disabled={!saved.enabled}
              value={draft.check_minutes || ''}
              onChange={(e) => change({ check_minutes: Number(e.target.value) })}
            />
          </Field>
        </div>
      </DraftForm>
      {storage && (
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
          <p className="min-w-0 flex-1">
            <span className="block text-[13px] font-medium text-ink-2">{t('storage_folder')}</span>
            <span className="font-mono text-[13px] break-all">{storage}</span>
          </p>
          <CopyButton text={storage} />
        </div>
      )}
    </div>
  )
}

function ScreenRules({ saved }: { saved: ScreenPolicy }) {
  const { t } = useI18n()
  const { draft, change, flip, form } = useRules('ekranlar', '/screens/policy', 'screen-policy', saved)
  return (
    <div className="flex flex-col gap-6">
      <Switch
        label={t('screens_record')}
        hint={t('screens_record_hint')}
        on={saved.record}
        busy={flip.isPending}
        onChange={(record) => flip.mutate({ ...saved, record })}
      />
      <ErrorNote error={flip.error} />
      <DraftForm {...form}>
        <div className="grid gap-4 sm:grid-cols-2">
          <Field label={t('screens_keep')} hint={t('screens_keep_hint')}>
            <Input
              type="number"
              min={1}
              max={3650}
              required
              value={draft.keep_days || ''}
              onChange={(e) => change({ keep_days: Number(e.target.value) })}
            />
          </Field>
          <Field label={t('screens_idle')} hint={t('screens_idle_hint')}>
            <Input
              type="number"
              min={1}
              max={480}
              required
              value={draft.idle_minutes || ''}
              onChange={(e) => change({ idle_minutes: Number(e.target.value) })}
            />
          </Field>
        </div>
      </DraftForm>
    </div>
  )
}
