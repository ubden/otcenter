import type { Entry } from '../../../api/queries'
import type { Device, DeviceStatus } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { isReporter, measured } from './readings'

/**
 * The one number that stands under a device: how fast it answers, or what it measures when
 * something else answers for it.
 */
export function useFigure() {
  const { locale } = useI18n()
  return (device: Device, status: DeviceStatus | undefined, entry: Entry | undefined) => {
    if (!isReporter(entry, device.driver)) {
      return status?.latency_ms == null ? undefined : `${Math.max(1, status.latency_ms)} ms`
    }
    const first = measured(status).values[0]
    return first && `${first.value.toLocaleString(locale, { maximumFractionDigits: 1 })} ${first.unit}`
  }
}
