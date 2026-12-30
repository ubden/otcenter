import { Download, RefreshCw, Settings2 } from 'lucide-react'
import { type ReactNode, useState } from 'react'
import { Link } from 'react-router'
import { api } from '../../../api/client'
import { useDataJob, useLastRound } from '../../../api/data'
import { useCan, useChange, useDrivers, useStatus } from '../../../api/queries'
import type { DataWay, DataWork, Device, DeviceData, Job } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, DriverSays, ErrorNote, Facts, Heading, Modal, Switch } from '../../../ui/base'
import { Mark, shown } from '../../../ui/device'
import { useMoments } from '../../log/time'
import { fileSize } from '../history/words'
import { FileList } from './FileList'
import { Gaps } from './Gaps'
import { shownPath } from './names'
import { helpOf, inputOf, type State, shownGaps, stateOf } from './state'
import { usePace, useSaveWay, useSpan, WayForm } from './WayForm'

/** What came from the panel, how the last round went, and the settings beside it. */
export function Kept({ device, data, way }: { device: Device; data: DeviceData; way: DataWay }) {
  const [editing, setEditing] = useState(false)
  const { t } = useI18n()
  return (
    <div className="grid items-start gap-x-14 gap-y-12 xl:grid-cols-[minmax(0,1fr)_20rem]">
      <div className="flex min-w-0 flex-col gap-12">
        <Standing device={device} way={way} onEdit={() => setEditing(true)} />
        <FileList device={device} kind="recipe" waits={way.done_at === null} />
        <FileList device={device} kind="log" waits={way.done_at === null} />
      </div>
      <Settings device={device} data={data} way={way} onEdit={() => setEditing(true)} />
      {editing && (
        <Modal title={t('data_form_h')} wide onClose={() => setEditing(false)}>
          <WayForm
            device={device}
            start={{ ...inputOf(way), enabled: true }}
            submit={t(way.enabled ? 'save' : 'data_turn_on')}
            onSaved={() => setEditing(false)}
            onCancel={() => setEditing(false)}
          />
        </Modal>
      )}
    </div>
  )
}

/** How the files stand, in a sentence, and what somebody can do about it. */
function Standing({ device, way, onEdit }: { device: Device; way: DataWay; onEdit: () => void }) {
  const { t, ago } = useI18n()
  const { on } = useMoments()
  const engineer = useCan('engineer')
  const operator = useCan('operator')
  const status = useStatus(device.id)
  const job = useDataJob(device.id)
  const last = useLastRound(device.id)
  const fetch = useChange(() => api<Job>('POST', `/devices/${device.id}/data/fetch`), 'jobs')
  const state = stateOf(way, job)
  const silent = shown(device, status) === 'offline'
  const failed = state === 'person' || state === 'again'
  const help = failed && helpOf(way.error_code)
  const gaps = shownGaps(way)
  const titles: Record<State, string> = {
    off: t('data_s_off'),
    queued: t('job_queued'),
    running: t('data_s_running'),
    waits: t(silent ? 'data_s_silent' : way.done_at === null ? 'data_s_waits' : 'data_s_waits_new'),
    person: t('data_s_person'),
    again: t('data_s_again'),
    partly: t('data_s_partly', { t: ago(way.done_at ?? 0) }),
    fine: t('data_s_fine', { t: ago(way.done_at ?? 0) }),
  }
  const next =
    way.enabled && way.due_at !== null && !job
      ? silent
        ? t('data_next_silent')
        : way.due_at > Date.now()
          ? t(state === 'again' ? 'data_next_try' : 'data_next', { t: on(way.due_at, true) })
          : t('data_next_now')
      : ''
  return (
    <section aria-label={t('tab_data')}>
      <div className="flex flex-wrap items-start justify-between gap-x-8 gap-y-4">
        <div className="min-w-0 flex-1 basis-80">
          <h2
            role="status"
            className="flex items-start gap-3 text-[26px] leading-tight font-[620] tracking-[-0.022em] text-balance [font-stretch:112%]"
          >
            {failed && <Mark c="warning" size={20} className="mt-1.5" />}
            {titles[state]}
          </h2>
          {failed && (
            <div className="mt-2 max-w-prose">
              <p className="font-medium">
                {t(`err_${way.error_code}` as 'err_device_auth')}
                {way.error_code?.startsWith('device_') && (
                  <DriverSays kind={way.error_code.slice(7)} words={way.error_text} />
                )}
                {way.error_code === 'data_not_ready' && <DriverSays kind="precondition" words={way.error_text} />}
              </p>
              {help && <p className="mt-1 text-ink-2">{t(`data_help_${help}`)}</p>}
              {way.done_at !== null && (
                <p className="mt-1 text-ink-2">{t('data_last_good', { t: on(way.done_at, true) })}</p>
              )}
            </div>
          )}
          {state === 'off' && <p className="mt-1.5 max-w-prose text-ink-2">{t('data_s_off_p')}</p>}
          {!failed && last && !job && way.enabled && <Outcome job={last} />}
          {next && <p className="mt-1.5 max-w-prose text-ink-2">{next}</p>}
          <p className="mt-1.5 max-w-prose text-[13px] text-ink-3">
            {t('data_no_project')}{' '}
            <Link to="?sekme=history" replace className="font-medium whitespace-nowrap text-accent hover:underline">
              {t('tab_history')}
            </Link>
          </p>
        </div>
        <div className="flex flex-wrap gap-2">
          {way.enabled && operator && (
            <Button
              variant={state === 'person' && engineer ? 'plain' : 'primary'}
              className={cx(state === 'person' && 'order-1')}
              busy={fetch.isPending || !!job}
              onClick={() => fetch.mutate(undefined)}
            >
              {failed ? <RefreshCw size={16} /> : <Download size={16} />}
              {t(failed ? 'retry' : 'data_fetch')}
            </Button>
          )}
          {engineer && (state === 'person' || state === 'off') && (
            <Button variant="primary" onClick={onEdit}>
              <Settings2 size={16} />
              {t(state === 'off' ? 'data_turn_on' : 'nav_settings')}
            </Button>
          )}
        </div>
      </div>
      {job && <Round job={job} />}
      {fetch.error && (
        <div className="mt-4">
          <ErrorNote error={fetch.error} />
        </div>
      )}
      {!job && way.enabled && gaps.length > 0 && (
        <div className="mt-5 max-w-2xl">
          <h3 className="mb-2 font-semibold">{t('data_gaps_h')}</h3>
          <Gaps gaps={gaps} />
        </div>
      )}
    </section>
  )
}

/** What the last round has brought, in one line. */
function Outcome({ job }: { job: Job }) {
  const { t, locale } = useI18n()
  const work = job.result as Partial<DataWork> | null
  if (job.state !== 'done' || work?.files === undefined) return null
  const news = [
    work.recipes && t('data_o_recipes', { n: work.recipes }),
    work.logs && t('data_o_logs', { n: work.logs }),
  ].filter(Boolean)
  return (
    <p className="mt-1.5 text-ink-2">
      {t('data_o_read', { n: work.files, size: fileSize(work.bytes ?? 0, locale) })}{' '}
      {news.length ? `${news.join(', ')}.` : t('data_o_same')}
    </p>
  )
}

/** The files as they come in. */
function Round({ job }: { job: Job }) {
  const { t } = useI18n()
  const share = job.total ? job.done / job.total : 0
  return (
    <div className="mt-5 max-w-2xl">
      <div
        role="progressbar"
        aria-label={t('data_s_running')}
        aria-valuenow={Math.round(share * 100)}
        className="h-1.5 overflow-hidden rounded-full bg-line"
      >
        <span
          className="block h-full origin-left rounded-full bg-ink transition-transform duration-300"
          style={{ transform: `scaleX(${share})` }}
        />
      </div>
      <p className="mt-2 flex justify-between gap-4 text-[13px] text-ink-2">
        <span className="min-w-0 truncate font-mono">{shownPath(job.step) || t('data_listing')}</span>
        {!!job.total && (
          <span className="shrink-0 tabular-nums">
            {job.done} / {job.total}
          </span>
        )}
      </p>
    </div>
  )
}

function Settings({
  device,
  data,
  way,
  onEdit,
}: {
  device: Device
  data: DeviceData
  way: DataWay
  onEdit: () => void
}) {
  const { t, text, locale } = useI18n()
  const engineer = useCan('engineer')
  const driver = useDrivers().data?.find((d) => d.id === way.driver)
  const save = useSaveWay(device)
  const pace = usePace()
  const span = useSpan()
  const ask = driver?.options.find((o) => o.key === 'panel')?.ask
  const panel = typeof ask === 'object' ? ask.one_of.find((c) => c.value === way.options.panel) : undefined
  const mono = (x: ReactNode) => <span className="font-mono text-[13px] wrap-anywhere">{x}</span>
  return (
    <aside className="flex min-w-0 flex-col gap-10">
      <section>
        <Heading
          actions={
            engineer && (
              <Button small variant="quiet" onClick={onEdit}>
                <Settings2 size={14} />
                {t('edit')}
              </Button>
            )
          }
        >
          {t('nav_settings')}
        </Heading>
        <div className="border-t border-line py-3">
          <Switch
            label={t('data_on')}
            on={way.enabled}
            disabled={!engineer}
            busy={save.isPending}
            onChange={(on) => save.mutate({ input: { ...inputOf(way), enabled: on }, fetch: false })}
          />
          <ErrorNote error={save.error} />
          {!engineer && <p className="mt-1.5 text-[13px] text-ink-3">{t('schedule_engineer')}</p>}
        </div>
        <Facts
          className={cx(!way.enabled && 'opacity-60')}
          rows={[
            [t('data_f_pace'), pace(way.every_hours)],
            [t('data_recipes'), t('data_keep_ever')],
            [t('data_logs'), span(way.keep_days)],
            [t('data_f_panel'), text(panel?.label)],
            [t('folder'), way.options.panel === 'got2000' && mono(way.options.folder || 'A:/')],
            [t('data_f_user'), way.username && mono(way.username)],
            [t('port'), String(way.port ?? driver?.default_port ?? '')],
            [t('data_f_words'), way.options.panel !== 'weintek' && way.recipe_words.join(', ')],
          ]}
        />
      </section>
      {data.totals.contents > 0 && (
        <section>
          <Heading>{t('data_stored')}</Heading>
          <p className="text-ink-2">
            {t('data_stored_p', {
              r: data.totals.recipes,
              l: data.totals.logs,
              n: data.totals.contents,
              size: fileSize(data.totals.bytes, locale),
            })}
          </p>
        </section>
      )}
    </aside>
  )
}
