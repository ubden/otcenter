import { FileX2, History, SlidersHorizontal } from 'lucide-react'
import { type ReactNode, useEffect, useRef, useState } from 'react'
import { Link } from 'react-router'
import { type Entry, useCan } from '../../../api/queries'
import type { Device, DeviceData } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, Heading } from '../../../ui/base'
import { DeviceArt } from '../../../ui/device'
import { firstInput, handsOut } from './state'
import { WayForm } from './WayForm'

/** Before anybody has set it up: what would come in, what would not, and the way to begin. */
export function Invite({ device, entry, data }: { device: Device; entry: Entry | undefined; data: DeviceData }) {
  const { t } = useI18n()
  const engineer = useCan('engineer')
  const [open, setOpen] = useState(false)
  const form = useRef<HTMLElement>(null)
  // The button that opened the form is gone, so the keyboard goes on in it.
  useEffect(() => {
    if (open) form.current?.querySelector<HTMLElement>('select, input')?.focus()
  }, [open])
  const known = !!entry && !!handsOut(entry.family, entry.model)
  return (
    <div className="flex max-w-5xl flex-col gap-10">
      <section className="grid items-center gap-x-14 gap-y-8 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.1fr)]">
        <div>
          <h2 className="text-[26px] leading-tight font-[620] tracking-[-0.022em] text-balance [font-stretch:112%]">
            {t('data_invite_h')}
          </h2>
          <p className="mt-2 max-w-prose text-ink-2">{t('data_invite_p')}</p>
          <p className="mt-2 max-w-prose text-ink-2">{t('data_no_project')}</p>
          {!known && <p className="mt-2 max-w-prose text-[13px] text-ink-3">{t('data_invite_unsure')}</p>}
          {!device.host ? (
            <p className="mt-5 font-medium">{t('err_data_no_address')}</p>
          ) : !engineer ? (
            <p className="mt-5 font-medium">{t('data_invite_engineer')}</p>
          ) : (
            !open && (
              <Button variant="primary" className="mt-5" onClick={() => setOpen(true)}>
                {t('data_set_up')}
              </Button>
            )
          )}
        </div>
        <div className="flex items-center gap-1 sm:gap-2">
          <span className="grid w-26 shrink-0 place-items-center sm:w-40">
            <DeviceArt model={entry?.model} fit={{ w: 160, h: 130 }} className="max-sm:[zoom:0.65]" />
          </span>
          <ul className="flex min-w-0 flex-1 flex-col gap-5">
            <Lane icon={<SlidersHorizontal size={18} />} name={t('data_recipes')} note={t('data_lane_recipes')} />
            <Lane icon={<History size={18} />} name={t('data_logs')} note={t('data_lane_logs')} />
            <Lane
              stays
              icon={<FileX2 size={18} />}
              name={t('data_lane_project')}
              note={
                <>
                  {t('data_lane_project_p')}{' '}
                  <Link to="?sekme=history" replace className="font-medium text-accent hover:underline">
                    {t('tab_history')}
                  </Link>
                </>
              }
            />
          </ul>
        </div>
      </section>
      {open && (
        <section ref={form} className="border-t border-line pt-8">
          <Heading>{t('data_form_h')}</Heading>
          <WayForm
            device={device}
            start={firstInput(data.panel)}
            submit={t('data_turn_on')}
            onCancel={() => setOpen(false)}
          />
        </section>
      )}
    </div>
  )
}

/** One kind of file on its way out of the panel, or the one that stays there. */
function Lane({ icon, name, note, stays }: { icon: ReactNode; name: string; note: ReactNode; stays?: boolean }) {
  return (
    <li className="flex items-center gap-3">
      <span aria-hidden="true" className={cx('flex w-7 shrink-0 items-center sm:w-14', stays && 'text-line-strong')}>
        <span className={cx('h-0.5 flex-1', stays ? 'dashed-line' : 'bg-line-strong')} />
        <span className={cx('rounded-full', stays ? 'h-3 w-0.5 bg-ink-3' : 'size-2 bg-ink')} />
      </span>
      <span
        aria-hidden="true"
        className={cx(
          'grid size-10 shrink-0 place-items-center rounded-xl max-sm:hidden',
          stays ? 'border border-dashed border-line-strong text-ink-3' : 'bg-ink/6 text-ink',
        )}
      >
        {icon}
      </span>
      <span className="min-w-0">
        <span className={cx('block font-semibold', stays && 'text-ink-2')}>{name}</span>
        <span className="block text-[13px] text-ink-2">{note}</span>
      </span>
    </li>
  )
}
