import { useMutation, useQueryClient } from '@tanstack/react-query'
import { ChevronDown, PlugZap } from 'lucide-react'
import { useState } from 'react'
import { api } from '../../../api/client'
import { addJob, useDrivers } from '../../../api/queries'
import type { DataTrial, DataWay, DataWayInput, Device, DeviceData, Job } from '../../../api/types'
import { type Key, useI18n } from '../../../i18n'
import { Button, ErrorNote, Field, Input, Loading, Select, Switch } from '../../../ui/base'
import { PasswordInput } from '../../../ui/PasswordInput'
import type { Options } from '../../devices/connection'
import { OptionFields } from '../../devices/Option'
import { choices, connectionOf, wordsOf } from './state'
import { TrialResult } from './TrialResult'

const HOURS = [1, 4, 12, 24, 72, 168]
const DAYS = [30, 90, 365, 1095]

/** Saves the way, and fetches at once when it is on. */
export function useSaveWay(device: Device) {
  const client = useQueryClient()
  return useMutation({
    mutationFn: async ({ input, fetch }: { input: DataWayInput; fetch: boolean }) => {
      const way = await api<DataWay>('PUT', `/devices/${device.id}/data`, input)
      // The settings are saved, whatever becomes of this; the schedule tries it as well.
      const job = fetch ? await api<Job>('POST', `/devices/${device.id}/data/fetch`).catch(() => undefined) : undefined
      return { way, job }
    },
    onSuccess: ({ way, job }) => {
      client.setQueryData<DeviceData>(['data', device.id], (old) => old && { ...old, way })
      if (job) addJob(job)
      return client.invalidateQueries({ queryKey: ['data', device.id] })
    },
  })
}

/** Where the files lie, how often they are fetched and how long they stay. */
export function WayForm({
  device,
  start,
  submit,
  onSaved,
  onCancel,
}: {
  device: Device
  start: DataWayInput
  submit: string
  onSaved?: () => void
  onCancel: () => void
}) {
  const { t, has } = useI18n()
  const driver = useDrivers().data?.find((d) => d.id === start.driver)
  const [f, setF] = useState(start)
  const [words, setWords] = useState(start.recipe_words.join(', '))
  const input: DataWayInput = { ...f, recipe_words: wordsOf(words) }
  const set = (c: Partial<DataWayInput>) => setF((old) => ({ ...old, ...c }))
  const save = useSaveWay(device)
  const trial = useMutation({
    mutationFn: async (tried: DataWayInput) => ({
      of: connectionOf(tried),
      found: await api<DataTrial>('POST', `/devices/${device.id}/data/test`, tried),
    }),
  })
  // Another account or folder has not been tried yet.
  const isAbout = !!trial.variables && connectionOf(trial.variables) === connectionOf(input)
  if (!driver) return <Loading className="px-0 sm:px-0" />
  const options = f.options as Options
  const panel = options.panel ?? ''
  const account = `data_account_${panel}`
  const kept = start.password === null
  return (
    <form
      className="grid items-start gap-x-12 gap-y-8 lg:grid-cols-[minmax(0,1fr)_19rem]"
      onSubmit={(e) => {
        e.preventDefault()
        if (!save.isPending) save.mutate({ input, fetch: input.enabled }, { onSuccess: onSaved })
      }}
    >
      <div className="flex min-w-0 flex-col gap-7">
        <fieldset className="flex flex-col gap-4">
          <legend className="mb-3 font-semibold">{t('data_f_where')}</legend>
          <OptionFields
            driver={driver}
            options={options}
            which={(key) => key !== 'active'}
            onChange={(next) => set({ options: next })}
          />
          <div className="grid items-start gap-4 sm:grid-cols-2">
            <Field label={t('data_f_user')} hint={has(account) ? t(account) : t('data_account')}>
              <Input
                value={f.username}
                onChange={(e) => set({ username: e.target.value })}
                autoComplete="off"
                autoCapitalize="none"
                spellCheck={false}
              />
            </Field>
            <Field label={t('password')} hint={kept && f.password === null ? t('password_kept') : t('data_f_open')}>
              <PasswordInput
                value={f.password ?? ''}
                placeholder={kept && f.password === null ? '••••••••' : undefined}
                onChange={(e) => set({ password: e.target.value })}
                autoComplete="new-password"
              />
            </Field>
          </div>
          <details className="group" open={f.port !== null || options.active === 'on'}>
            <summary className="flex min-h-8 w-fit list-none items-center gap-1.5 text-[13px] font-medium text-ink-2 hover:text-ink [&::-webkit-details-marker]:hidden">
              {t('data_f_more')}
              <ChevronDown
                size={15}
                aria-hidden="true"
                className="text-ink-3 transition-transform group-open:rotate-180"
              />
            </summary>
            <div className="flex flex-col gap-4 pt-3">
              <Field label={t('port')} className="sm:w-1/2 sm:pr-2">
                <Input
                  type="number"
                  min={1}
                  max={65535}
                  value={f.port ?? ''}
                  placeholder={String(driver.default_port)}
                  onChange={(e) => set({ port: e.target.value ? Number(e.target.value) : null })}
                />
              </Field>
              <OptionFields
                driver={driver}
                options={options}
                which={(key) => key === 'active'}
                onChange={(next) => set({ options: next })}
              />
            </div>
          </details>
        </fieldset>
        <fieldset className="flex flex-col gap-4 border-t border-line pt-6">
          <legend className="float-left font-semibold">{t('data_f_when')}</legend>
          <div className="clear-both grid items-start gap-4 sm:grid-cols-2">
            <Field label={t('data_f_pace')} hint={t('data_f_pace_p')}>
              <Select value={f.every_hours} onChange={(e) => set({ every_hours: Number(e.target.value) })}>
                {choices(HOURS, f.every_hours).map((n) => (
                  <option key={n} value={n}>
                    <Pace hours={n} />
                  </option>
                ))}
              </Select>
            </Field>
            <Field label={t('data_f_keep')} hint={t('data_f_keep_p')}>
              <Select
                value={f.keep_days ?? ''}
                onChange={(e) => set({ keep_days: e.target.value ? Number(e.target.value) : null })}
              >
                {choices(DAYS, f.keep_days).map((n) => (
                  <option key={n} value={n}>
                    <Span days={n} />
                  </option>
                ))}
                <option value="">{t('data_keep_ever')}</option>
              </Select>
            </Field>
          </div>
          {/* A Weintek has a folder of its own for recipes. */}
          {panel !== 'weintek' && (
            <Field label={t('data_f_words')} hint={t('data_f_words_p')}>
              <Input value={words} onChange={(e) => setWords(e.target.value)} spellCheck={false} />
            </Field>
          )}
          <Switch
            label={t('data_f_events')}
            hint={t('data_f_events_p')}
            on={f.log_events}
            onChange={(on) => set({ log_events: on })}
          />
        </fieldset>
      </div>
      <div className="flex min-w-0 flex-col gap-4 lg:sticky lg:top-6">
        <p className="max-w-prose text-[13px] text-ink-2">{t('data_try_p')}</p>
        <Button className="self-start" busy={trial.isPending} disabled={!panel} onClick={() => trial.mutate(input)}>
          <PlugZap size={16} />
          {t(trial.isPending ? 'testing' : 'test_connection')}
        </Button>
        <div aria-live="polite">
          {isAbout && !trial.isPending && (
            <>
              <ErrorNote error={trial.error} />
              {trial.data && <TrialResult found={trial.data.found} words={panel !== 'weintek'} />}
            </>
          )}
        </div>
      </div>
      <div className="flex flex-col gap-3 border-t border-line pt-5 lg:col-span-2">
        <ErrorNote error={save.error} />
        <div className="flex flex-wrap items-center gap-2">
          <Button type="submit" variant="primary" busy={save.isPending} disabled={!panel}>
            {submit}
          </Button>
          <Button onClick={onCancel}>{t('cancel')}</Button>
        </div>
      </div>
    </form>
  )
}

const HOUR_NAMES: Record<number, Key> = { 1: 'data_pace_1', 24: 'data_pace_24', 168: 'data_pace_168' }

/** How often, in the words of everyday life. */
export function usePace() {
  const { t } = useI18n()
  return (hours: number) => {
    const name = HOUR_NAMES[hours]
    if (name) return t(name)
    return hours % 24 ? t('data_pace_hours', { n: hours }) : t('data_pace_days', { n: hours / 24 })
  }
}

export function useSpan() {
  const { t } = useI18n()
  return (days: number | null) => {
    if (days === null) return t('data_keep_ever')
    return days % 365 ? t('data_keep_days', { n: days }) : t('data_keep_years', { n: days / 365 })
  }
}

const Pace = ({ hours }: { hours: number }) => usePace()(hours)
const Span = ({ days }: { days: number }) => useSpan()(days)
