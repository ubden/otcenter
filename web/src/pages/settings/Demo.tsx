import { Link } from 'react-router'
import { api } from '../../api/client'
import { queryClient, useChange, useDemo, useDevices, useLibrary, useStatuses } from '../../api/queries'
import type { DemoAction, DemoDevice } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, ErrorNote } from '../../ui/base'
import { DeviceArt, StateLabel, shown } from '../../ui/device'
import { Ready } from './parts'

export const Demo = () => (
  <Ready query={useDemo()}>{(demo) => (demo.length ? <DemoPlant demo={demo} /> : <Install />)}</Ready>
)

function Install() {
  const { t } = useI18n()
  const install = useChange(() => api('POST', '/demo'), 'demo', 'devices', 'areas')
  return (
    <div className="flex flex-col items-start gap-3">
      <p className="text-ink-2">{t('demo_none')}</p>
      <ErrorNote error={install.error} />
      <Button busy={install.isPending} onClick={() => install.mutate()}>
        {t('demo_install')}
      </Button>
    </div>
  )
}

function DemoPlant({ demo }: { demo: DemoDevice[] }) {
  const { t } = useI18n()
  const devices = useDevices().data
  const statuses = useStatuses()
  const { byId } = useLibrary()
  const act = useChange(async ({ host, action, id }: { host: string; action: DemoAction; id?: string }) => {
    await api('POST', `/demo/${host}`, action)
    // Shows the effect at once instead of at the next round.
    if (id)
      await api('POST', `/devices/${id}/check`).catch(() => queryClient.invalidateQueries({ queryKey: ['status'] }))
  })
  return (
    <>
      <ul className="divide-y divide-line">
        {demo.map(({ host, actions }) => {
          const device = devices?.find((x) => x.host === host)
          const status = device && statuses.get(device.id)
          return (
            <li
              key={host}
              className="grid grid-cols-[4.5rem_minmax(0,1fr)] items-center gap-x-4 py-4 first:pt-0 last:pb-0"
            >
              <span className="grid h-16 place-items-center">
                {device && (
                  <DeviceArt
                    model={byId.get(device.model_id ?? '')?.model}
                    status={status ?? null}
                    fit={{ w: 72, h: 64 }}
                  />
                )}
              </span>
              <div className="min-w-0">
                <p className="flex flex-wrap items-baseline gap-x-2.5">
                  {device ? (
                    <Link to={`/cihaz/${device.id}`} viewTransition className="font-medium hover:underline">
                      {device.name}
                    </Link>
                  ) : (
                    <span className="text-ink-2">{t('demo_removed')}</span>
                  )}
                  <span className="font-mono text-[13px] text-ink-3">{host}</span>
                  {device && <StateLabel c={shown(device, status)} className="text-[13px] max-sm:w-full sm:ml-auto" />}
                </p>
                <div className="mt-2 flex flex-wrap gap-1.5">
                  {actions.map((action) => (
                    <Button
                      key={action}
                      small
                      busy={act.isPending && act.variables.host === host && act.variables.action === action}
                      onClick={() => act.mutate({ host, action, id: device?.id })}
                    >
                      {t(`d_${action}`)}
                    </Button>
                  ))}
                </div>
              </div>
            </li>
          )
        })}
      </ul>
      {act.error && (
        <div className="mt-3">
          <ErrorNote error={act.error} />
        </div>
      )}
    </>
  )
}
