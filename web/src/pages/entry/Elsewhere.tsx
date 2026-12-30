import { useI18n } from '../../i18n'
import { Mark } from '../../ui/device'

/** The server accepts the setup and the way back only from its own computer. */
export const HERE = /^(localhost|127\.\d+\.\d+\.\d+|\[::1\])$/.test(location.hostname)

/** Where the setup has to be opened. `refused` when the server has just said no. */
export function Elsewhere({ refused }: { refused?: boolean }) {
  const { t } = useI18n()
  return (
    <p role={refused ? 'alert' : undefined} className="flex gap-2.5 text-[13px]">
      <Mark c="warning" size={16} className="mt-0.5" />
      {t('setup_elsewhere', { port: location.port || '80' })}
    </p>
  )
}
