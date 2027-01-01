import { useMemo } from 'react'
import { fullName, useBridges, useDrivers, useLibrary, useUsers } from '../../api/queries'
import type { AuditEntry, Text } from '../../api/types'
import { type Key, useI18n } from '../../i18n'
import { timeOfDay } from '../../ui/clock'
import { detailOf } from './actions'

const text = (x: unknown) => (x === null || x === undefined ? '' : String(x))

/** Names instead of ids, and what an entry holds besides its sentence. */
export function useTold() {
  const { t, has, text: told } = useI18n()
  const users = useUsers().data
  const { byId } = useLibrary()
  const drivers = useDrivers().data
  const bridges = useBridges().data
  return useMemo(() => {
    const names = new Map(users?.map((u) => [u.username.toLowerCase(), u.name]))
    const nameOf = (user: string) =>
      user === 'console' ? t('audit_console') : names.get(user.toLowerCase()) || user || t('audit_nobody')
    const word = (key: string, or: string) => (has(key) ? t(key as Key) : or)
    const pair = (key: Key, value: unknown) => (text(value) ? `${t(key)}: ${text(value)}` : '')
    const onOff = (key: Key, on: unknown) => `${t(key)}: ${t(on ? 'on' : 'off')}`
    const model = (id: unknown) => {
      const entry = byId.get(text(id))
      return entry ? fullName(entry) : text(id)
    }

    const notes = (a: AuditEntry): (string | false)[] => {
      const d = detailOf(a)
      const changed = (key: Key, value: unknown, say = text) => {
        const [from, to] = Array.isArray(value) ? value : []
        return text(from) !== text(to) && `${t(key)}: ${say(from) || t('none')} → ${say(to) || t('none')}`
      }
      const driver = (id: unknown) => drivers?.find((x) => x.id === id)?.name ?? text(id)
      switch (a.action) {
        case 'user.create':
          return [pair('role', word(`r_${d.role}`, text(d.role)))]
        case 'user.delete':
          return [text(d.name), pair('role', word(`r_${d.role}`, text(d.role)))]
        case 'user.update':
          return [pair('role', word(`r_${d.role}`, text(d.role))), t(d.disabled ? 'account_off' : 'account_on')]
        case 'device.create':
        case 'device.delete':
          return [model(d.model), text(d.host)]
        case 'device.update': {
          const list = [
            changed('name', d.name),
            changed('address', d.host),
            changed('protocol', d.driver, driver),
            changed('program_way', d.program, driver),
          ]
          return list.some(Boolean) ? list : [t('audit_device_same')]
        }
        case 'watch.create':
        case 'watch.delete':
          return [
            text(d.path),
            text(d.pattern),
            !!d.bridge && pair('watch_place', bridges?.find((b) => b.id === d.bridge)?.name ?? d.bridge),
          ]
        case 'version.import':
          return [
            Array.isArray(d.files) && d.files.join(', '),
            d.version ? t('version_n', { n: text(d.version) }) : t('import_same'),
          ]
        case 'data.download':
        case 'version.download':
          return [text(d.file)]
        case 'version.update':
          return [text(d.note)]
        case 'program.restore':
          return [text(d.program), text(d.note)]
        case 'program.restored':
          return [!!d.from && t('wb_saved', { n: text(d.from) }), word(`wb_${d.check}`, text(d.check))]
        case 'program.restore_failed':
          return [text(d.error)]
        case 'bridge.tools':
          return [Array.isArray(d.tools) && (d.tools.join(', ') || t('none'))]
        case 'load.start':
          return [text(d.program), text(d.mac)]
        case 'load.failed':
          return [told(d.text as Text | null)]
        case 'card.copy':
        case 'card.write':
        case 'card.written':
        case 'card.stop':
          return [text(d.card)]
        case 'card.write_failed':
          return [text(d.card), !!d.code && word(`err_${d.code}`, text(d.code))]
        case 'card_image.upload':
          return [text(d.file)]
        case 'card_image.note':
          return [text(d.note)]
        case 'screen.control':
          return [pair('audit_reason', d.reason)]
        case 'screen.end':
          return [word(`audit_end_${d.ending}`, word(`se_${d.ending}`, text(d.ending)))]
        case 'screen.settings':
          return d.reset
            ? []
            : [
                word(`sm_${d.method}`, text(d.method)),
                pair('address', d.host || d.url),
                pair('port', d.port),
                pair('screen_seats', d.seats),
                !!d.passwords_changed && t('audit_passwords'),
              ]
        case 'screen.policy':
          return [
            onOff('screens_record', d.record),
            pair('screens_keep', d.keep_days),
            pair('screens_idle', d.idle_minutes),
          ]
        case 'backup.policy':
          return [
            onOff('set_backups', d.enabled),
            pair('policy_daily', timeOfDay(Number(d.daily_at))),
            pair('policy_check', d.check_minutes),
          ]
        case 'copy_target.create':
        case 'copy_target.update':
        case 'copy_target.delete':
          return [
            text(d.path),
            !!d.images && t('copy_w_images'),
            !!d.screens && t('copy_w_screens'),
            d.enabled === false && t('copy_s_off'),
          ]
        case 'restore':
          return [
            text(d.from),
            pair('audit_from_computer', d.computer),
            pair('audit_from_day', d.day),
            Number(d.missing) > 0 && t('return_missing_h', { n: Number(d.missing) }),
          ]
        case 'network.search':
          return [pair('protocol', driver(d.driver))]
        case 'network.access':
          return [
            onOff('set_network', d.enabled),
            pair('port', d.port),
            pair('network_card', d.address ?? t('network_card_all')),
          ]
        case 'setup':
          return [pair('setup_storage', d.storage)]
        default:
          return []
      }
    }
    return { nameOf, notes: (a: AuditEntry) => notes(a).filter((x): x is string => !!x) }
  }, [t, has, told, users, byId, drivers, bridges])
}
