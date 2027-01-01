import type { AuditEntry } from '../../api/types'
import type { Key } from '../../i18n'

export const TOPICS = ['people', 'devices', 'programs', 'screens', 'settings', 'other'] as const
export type Topic = (typeof TOPICS)[number]

export type Detail = Record<string, unknown>
export const detailOf = (a: AuditEntry) => (a.detail ?? {}) as Detail

interface Action {
  topic: Topic
  sentence: Key | ((a: AuditEntry, d: Detail) => Key)
}

/** Every code that the server writes, with the sentence that says it. */
export const ACTIONS: Record<string, Action> = {
  login: { topic: 'people', sentence: 'au_login' },
  'user.create': { topic: 'people', sentence: 'au_user_create' },
  'user.update': { topic: 'people', sentence: 'au_user_update' },
  'user.delete': { topic: 'people', sentence: 'au_user_delete' },
  'user.password': {
    topic: 'people',
    sentence: (a) =>
      a.actor === 'console' ? 'au_password_console' : a.actor === a.target ? 'au_password_own' : 'au_password',
  },
  'recovery_code.create': { topic: 'people', sentence: 'au_recovery_code' },
  setup: { topic: 'settings', sentence: 'au_setup' },
  'demo.install': { topic: 'devices', sentence: 'au_demo' },
  'network.search': { topic: 'devices', sentence: 'au_network_search' },
  'area.create': { topic: 'devices', sentence: 'au_area_create' },
  'area.rename': { topic: 'devices', sentence: 'au_area_rename' },
  'area.delete': { topic: 'devices', sentence: 'au_area_delete' },
  'area.plan': { topic: 'devices', sentence: 'au_area_plan' },
  'area.plan_remove': { topic: 'devices', sentence: 'au_area_plan_remove' },
  'device.create': { topic: 'devices', sentence: 'au_device_create' },
  'device.update': { topic: 'devices', sentence: 'au_device_update' },
  'device.delete': { topic: 'devices', sentence: 'au_device_delete' },
  'device.password': {
    topic: 'devices',
    sentence: (_, d) => (d.stored ? 'au_device_password' : 'au_device_password_remove'),
  },
  'backup.start': { topic: 'programs', sentence: 'au_backup_start' },
  'backup.automatic': {
    topic: 'programs',
    sentence: (_, d) => (d.on ? 'au_backup_automatic_on' : 'au_backup_automatic_off'),
  },
  'watch.create': { topic: 'programs', sentence: 'au_watch_create' },
  'watch.delete': { topic: 'programs', sentence: 'au_watch_delete' },
  'version.import': { topic: 'programs', sentence: 'au_version_import' },
  'version.download': {
    topic: 'programs',
    sentence: (_, d) => (d.file ? 'au_version_file' : 'au_version_download'),
  },
  'version.update': {
    topic: 'programs',
    sentence: (_, d) =>
      d.approved === true
        ? 'au_version_approve'
        : d.approved === false
          ? 'au_version_approve_undo'
          : d.note
            ? 'au_version_note'
            : 'au_version_note_remove',
  },
  'data.settings': {
    topic: 'devices',
    sentence: (_, d) => (d.on ? 'au_data_on' : 'au_data_off'),
  },
  'data.fetch': { topic: 'devices', sentence: 'au_data_fetch' },
  'data.download': { topic: 'devices', sentence: 'au_data_download' },
  'program.settle': { topic: 'programs', sentence: 'au_program_settle' },
  'program.restore': { topic: 'programs', sentence: 'au_program_restore' },
  'program.restored': {
    topic: 'programs',
    sentence: (_, d) =>
      d.check === 'same'
        ? 'au_program_restored'
        : d.check === 'different'
          ? 'au_program_restored_other'
          : 'au_program_restored_open',
  },
  'program.restore_failed': { topic: 'programs', sentence: 'au_program_restore_failed' },
  'load.settings': { topic: 'programs', sentence: 'au_load_settings' },
  'load.start': { topic: 'programs', sentence: 'au_load_start' },
  'load.restart': { topic: 'programs', sentence: 'au_load_restart' },
  'load.done': { topic: 'programs', sentence: 'au_load_done' },
  'load.failed': { topic: 'programs', sentence: 'au_load_failed' },
  'load.stop': { topic: 'programs', sentence: 'au_load_stop' },
  'card.copy': { topic: 'programs', sentence: 'au_card_copy' },
  'card.write': { topic: 'programs', sentence: 'au_card_write' },
  'card.written': { topic: 'programs', sentence: 'au_card_written' },
  'card.write_failed': { topic: 'programs', sentence: 'au_card_write_failed' },
  'card.stop': { topic: 'programs', sentence: 'au_card_stop' },
  'card_image.upload': { topic: 'programs', sentence: 'au_card_image_upload' },
  'card_image.computer': { topic: 'programs', sentence: 'au_card_image_computer' },
  'card_image.download': { topic: 'programs', sentence: 'au_card_image_download' },
  'card_image.note': {
    topic: 'programs',
    sentence: (_, d) => (d.note ? 'au_card_image_note' : 'au_card_image_note_remove'),
  },
  'screen.view': { topic: 'screens', sentence: 'au_screen_view' },
  'screen.control': { topic: 'screens', sentence: 'au_screen_control' },
  'screen.end': { topic: 'screens', sentence: 'au_screen_end' },
  'screen.stop': { topic: 'screens', sentence: 'au_screen_stop' },
  'screen.replay': { topic: 'screens', sentence: 'au_screen_replay' },
  'screen.settings': {
    topic: 'screens',
    sentence: (_, d) => (d.reset ? 'au_screen_reset' : 'au_screen_settings'),
  },
  'screen.policy': { topic: 'settings', sentence: 'au_screen_policy' },
  'backup.policy': { topic: 'settings', sentence: 'au_backup_policy' },
  'copy_target.create': { topic: 'settings', sentence: 'au_copy_target_create' },
  'copy_target.update': { topic: 'settings', sentence: 'au_copy_target_update' },
  'copy_target.delete': { topic: 'settings', sentence: 'au_copy_target_delete' },
  'copy.start': { topic: 'programs', sentence: 'au_copy_start' },
  'copy.check': { topic: 'programs', sentence: 'au_copy_check' },
  'copy.stop': { topic: 'programs', sentence: 'au_copy_stop' },
  restore: { topic: 'settings', sentence: 'au_restore' },
  'network.access': { topic: 'settings', sentence: 'au_network' },
  'bridge.create': { topic: 'settings', sentence: 'au_bridge_create' },
  'bridge.tools': { topic: 'settings', sentence: 'au_bridge_tools' },
  'bridge.delete': { topic: 'settings', sentence: 'au_bridge_delete' },
  'update.check': { topic: 'settings', sentence: 'au_update_check' },
  'update.install': { topic: 'settings', sentence: 'au_update_install' },
  'update.stop': { topic: 'settings', sentence: 'au_update_stop' },
  'update.settings': { topic: 'settings', sentence: 'au_update_settings' },
}

export const topicOf = (a: AuditEntry): Topic => ACTIONS[a.action]?.topic ?? 'other'

export function sentenceOf(a: AuditEntry): Key {
  const sentence = ACTIONS[a.action]?.sentence ?? 'au_unknown'
  return typeof sentence === 'string' ? sentence : sentence(a, detailOf(a))
}

/** The same thing done again and again within a short time, newest first. */
export type Run = [AuditEntry, ...AuditEntry[]]

const PAUSE = 10 * 60_000

/** All that a reader would notice. The number of a session is new every time and says nothing. */
const gist = (a: AuditEntry) => JSON.stringify([a.actor, a.action, a.target, { ...detailOf(a), session: undefined }])

export function runs(list: AuditEntry[]): Run[] {
  const out: Run[] = []
  for (const a of list) {
    const run = out.at(-1)
    const last = run?.at(-1)
    if (run && last && last.at - a.at < PAUSE && gist(last) === gist(a)) run.push(a)
    else out.push([a])
  }
  return out
}
