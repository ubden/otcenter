import type { Key } from '../../i18n'
import type { Row } from './rows'

/** The rows as a file for a spreadsheet. */
export function downloadCsv(rows: Row[], t: (key: Key) => string) {
  // A leading apostrophe keeps spreadsheets from running a cell as a formula.
  const cell = (v: unknown) =>
    `"${String(v ?? '')
      .replace(/^[=+\-@\t\r]/, "'$&")
      .replaceAll('"', '""')}"`
  const columns: [Key, (r: Row) => unknown][] = [
    ['name', (r) => r.d.name],
    ['asset_tag', (r) => r.d.asset_tag],
    ['brand', (r) => r.entry?.vendor.name],
    ['model', (r) => r.entry?.model.name],
    ['area', (r) => r.area],
    ['address', (r) => r.address],
    ['condition', (r) => t(`c_${r.c}`)],
    ['id_order_code', (r) => r.s?.identity?.order_code ?? r.entry?.model.order_code],
    ['id_serial', (r) => r.s?.identity?.serial],
    ['id_firmware', (r) => r.s?.identity?.firmware],
    ['last_backup', (r) => (r.backupAt ? new Date(r.backupAt).toISOString() : '')],
    ['note', (r) => r.d.note],
  ]
  const lines = [columns.map(([key]) => cell(t(key))), ...rows.map((r) => columns.map(([, value]) => cell(value(r))))]
  const url = URL.createObjectURL(
    new Blob([`\ufeff${lines.map((l) => l.join(';')).join('\r\n')}`], { type: 'text/csv' }),
  )
  const a = Object.assign(document.createElement('a'), { href: url, download: 'otcenter-envanter.csv' })
  a.click()
  URL.revokeObjectURL(url)
}
