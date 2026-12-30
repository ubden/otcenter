import { ApiError } from '../../api/client'
import { useAppState, useCan } from '../../api/queries'
import type { Update, UpdateSettings } from '../../api/types'
import { useI18n } from '../../i18n'
import { Input, Switch } from '../../ui/base'
import { DraftForm, Setting } from './parts'
import { endOf } from './release'
import { useRules } from './useRules'

/** What happens without anybody: administrators decide it, engineers read it. */
export function UpdateRules({ u }: { u: Update }) {
  const { t } = useI18n()
  const admin = useCan('admin')
  const runs = useAppState().data?.version ?? ''
  if (!u.can_check) return null
  const givenUp = endOf(u, runs) === 'failed' ? u.last?.to : undefined
  if (admin) return <Rules u={u} givenUp={givenUp} />
  return (
    <p className="text-[13px] text-ink-3">
      {t(u.checks ? 'update_says_checks' : 'update_says_no_checks')}{' '}
      {!u.installs
        ? t('update_says_no_installs')
        : givenUp
          ? t('update_installs_given_up', { version: givenUp })
          : t('update_says_installs', { at: u.install_at })}
    </p>
  )
}

/** `givenUp` is a version that the server does not try again by itself. */
function Rules({ u, givenUp }: { u: Update; givenUp: string | undefined }) {
  const { t, error } = useI18n()
  const saved: UpdateSettings = { checks: u.checks, installs: u.installs, install_at: u.install_at }
  const { draft, change, flip, form } = useRules('hakkinda', '/update/settings', 'update', saved)
  const able = u.can_install === 'yes'
  const hint = !able
    ? // Beside a newer version the reason stands already.
      u.found
      ? t('update_installs_unable')
      : error(new ApiError(0, `update_${u.can_install}`, ''))
    : u.installs && !u.checks
      ? t('update_installs_unchecked')
      : u.installs && givenUp
        ? t('update_installs_given_up', { version: givenUp })
        : t('update_installs_p')
  return (
    <DraftForm {...form}>
      <Switch
        label={t('update_checks')}
        hint={t('update_checks_p')}
        on={u.checks}
        busy={flip.isPending}
        onChange={(checks) => flip.mutate({ ...saved, checks })}
      />
      <Switch
        label={t('update_installs')}
        hint={hint}
        on={u.installs}
        busy={flip.isPending}
        // Where it cannot work it can still be switched off.
        disabled={!able && !u.installs}
        onChange={(installs) => flip.mutate({ ...saved, installs })}
      />
      {u.installs && (
        <Setting label={t('update_at')} hint={t('update_at_p')}>
          {(links) => (
            <Input
              {...links}
              type="time"
              required
              className="w-32 tabular-nums"
              value={draft.install_at}
              onChange={(e) => e.target.value && change({ install_at: e.target.value })}
            />
          )}
        </Setting>
      )}
    </DraftForm>
  )
}
