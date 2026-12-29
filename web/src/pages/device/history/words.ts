import type { Version } from '../../../api/types'
import { useI18n } from '../../../i18n'

/** Who made a version. What was noticed in the device or in a folder has no known author. */
export function useAuthor() {
  const { t } = useI18n()
  return (v: Version) =>
    v.actor || (v.reason === 'change' || v.reason === 'folder' ? t('v_actor_unknown') : t('v_actor_program'))
}

export function fileSize(bytes: number, locale: string) {
  const step = Math.min(3, Math.floor(Math.log2(Math.max(bytes, 1)) / 10))
  const value = (bytes / 1024 ** step).toLocaleString(locale, { maximumFractionDigits: step ? 1 : 0 })
  return `${value} ${['B', 'KB', 'MB', 'GB'][step]}`
}
