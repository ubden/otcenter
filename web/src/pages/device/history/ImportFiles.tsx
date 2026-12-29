import { FileUp, X } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { api } from '../../../api/client'
import { useChange } from '../../../api/queries'
import type { Device, Version } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote, Field, IconButton, Input, Modal } from '../../../ui/base'
import { fileSize } from './words'

/** Files dropped anywhere on the page. Says whether some are being held above it now. */
export function useDrop(enabled: boolean, onFiles: (files: File[]) => void) {
  const [over, setOver] = useState(false)
  const take = useRef(onFiles)
  take.current = onFiles
  useEffect(() => {
    if (!enabled) return
    // Every element the pointer crosses sends its own enter and leave.
    let inside = 0
    const holds = (e: DragEvent) => e.dataTransfer?.types.includes('Files') ?? false
    const enter = (e: DragEvent) => {
      if (holds(e)) setOver(++inside > 0)
    }
    const leave = (e: DragEvent) => {
      if (holds(e)) setOver(--inside > 0)
    }
    const move = (e: DragEvent) => {
      if (holds(e)) e.preventDefault()
    }
    const drop = (e: DragEvent) => {
      inside = 0
      setOver(false)
      if (!holds(e)) return
      e.preventDefault()
      take.current([...(e.dataTransfer?.files ?? [])])
    }
    const events = { dragenter: enter, dragleave: leave, dragover: move, drop }
    for (const [name, on] of Object.entries(events)) addEventListener(name as 'drop', on)
    return () => {
      for (const [name, on] of Object.entries(events)) removeEventListener(name as 'drop', on)
    }
  }, [enabled])
  return over
}

/** A file replaces another one of the same name. */
export const merged = (old: File[], fresh: File[]) => [
  ...old.filter((f) => !fresh.some((x) => x.name === f.name)),
  ...fresh,
]

/** Shown above the page while files are held over it. */
export function DropHere({ device }: { device: Device }) {
  const { t } = useI18n()
  return (
    <div className="pointer-events-none fixed inset-3 z-50 grid place-items-center rounded-[20px] border-2 border-dashed border-accent bg-sheet/90">
      <div className="flex flex-col items-center gap-3 px-6 text-center">
        <FileUp size={34} strokeWidth={1.4} className="text-accent" />
        <p className="text-xl font-semibold">{t('drop_here', { name: device.name })}</p>
        <p className="text-ink-2">{t('drop_here_p')}</p>
      </div>
    </div>
  )
}

/** Adds the files of the vendor's software as a new version. */
export function ImportFiles({
  device,
  files,
  over,
  onFiles,
  onClose,
}: {
  device: Device
  files: File[]
  /** Files are being held above the window. */
  over: boolean
  onFiles: (files: File[]) => void
  onClose: () => void
}) {
  const { t, locale } = useI18n()
  const [note, setNote] = useState('')
  const input = useRef<HTMLInputElement>(null)
  /** The files that turned out to be the same as the last version. */
  const [same, setSame] = useState<File[]>()
  const isSame = same === files
  const send = useChange(() => {
    const form = new FormData()
    form.set('note', note)
    for (const f of files) form.append('files', f)
    return api<Version | undefined>('POST', `/devices/${device.id}/versions`, form)
  }, 'versions')
  return (
    <Modal
      title={t('import_files')}
      onClose={onClose}
      footer={
        <>
          <Button onClick={onClose}>{t(isSame ? 'close' : 'cancel')}</Button>
          <Button
            variant="primary"
            disabled={!files.length || isSame}
            busy={send.isPending}
            onClick={() => send.mutate(undefined, { onSuccess: (v) => (v ? onClose() : setSame(files)) })}
          >
            {t(send.isPending ? 'uploading' : 'add')}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <p className="text-ink-2">{t('import_p')}</p>
        <button
          type="button"
          data-first
          onClick={() => input.current?.click()}
          className={cx(
            'flex flex-col items-center gap-2 rounded-xl border border-dashed px-4 py-7 text-ink-2 transition-colors',
            over ? 'border-accent bg-accent-soft text-ink' : 'border-line-strong hover:bg-raised',
          )}
        >
          <FileUp size={22} strokeWidth={1.6} />
          {t('import_drop')}
        </button>
        <input
          ref={input}
          type="file"
          multiple
          hidden
          onChange={(e) => {
            onFiles(merged(files, [...(e.target.files ?? [])]))
            // The same file can be chosen again after it was taken out.
            e.target.value = ''
          }}
        />
        {files.length > 0 && (
          <ul className="divide-y divide-line border-y border-line">
            {files.map((f) => (
              <li key={f.name} className="flex items-center gap-3 py-1">
                <span className="min-w-0 flex-1 truncate font-medium" title={f.name}>
                  {f.name}
                </span>
                <span className="shrink-0 text-[13px] text-ink-3 tabular-nums">{fileSize(f.size, locale)}</span>
                <IconButton
                  label={t('import_leave_out', { name: f.name })}
                  disabled={send.isPending}
                  onClick={() => onFiles(files.filter((x) => x !== f))}
                >
                  <X size={15} />
                </IconButton>
              </li>
            ))}
          </ul>
        )}
        <Field label={`${t('note')} (${t('optional')})`} hint={t('note_hint')}>
          <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
        </Field>
        {isSame && (
          <p role="status" className="rounded-xl bg-raised px-4 py-2.5">
            {t('import_same')}
          </p>
        )}
        <ErrorNote error={send.error} />
      </div>
    </Modal>
  )
}
