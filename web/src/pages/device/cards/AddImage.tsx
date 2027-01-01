import { useMutation } from '@tanstack/react-query'
import { FileUp } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { api } from '../../../api/client'
import { queryClient, useJobs } from '../../../api/queries'
import type { CardImage, Device } from '../../../api/types'
import { useI18n } from '../../../i18n'
import { Button, cx, ErrorNote, Field, Input, Modal } from '../../../ui/base'
import { useToasts } from '../../../ui/Toasts'
import { useDrop } from '../history/ImportFiles'
import { fileSize } from '../history/words'
import { Working } from './Working'
import { isBare, isPossible } from './work'

/** Keeps an image that was made with another program. */
export function AddImage({ device, onClose }: { device: Device; onClose: () => void }) {
  const { t, locale, error: errorText } = useI18n()
  const [file, setFile] = useState<File>()
  const [note, setNote] = useState('')
  const input = useRef<HTMLInputElement>(null)
  const line = useRef<AbortController>(undefined)
  /** The upload goes on when this dialog is closed. */
  const away = useRef(false)
  useEffect(() => {
    away.current = false
    return () => {
      away.current = true
    }
  }, [])
  const send = useMutation({
    mutationFn: (f: File) => {
      line.current = new AbortController()
      const about = new URLSearchParams({ name: f.name, note })
      return api<CardImage>('POST', `/devices/${device.id}/card-images?${about}`, f, line.current.signal)
    },
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['card-images', device.id] }),
    onError: (e) => {
      const to = `/cihaz/${device.id}?sekme=cards`
      if (away.current && !line.current?.signal.aborted)
        useToasts.getState().show({ title: device.name, text: errorText(e), to, mark: 'warning' })
    },
  })
  const job = useJobs().data?.find((j) => j.kind === 'card_upload' && j.device_id === device.id && !j.finished_at)
  const over = useDrop(!send.isPending, ([first]) => choose(first))
  const choose = (f: File | undefined) => {
    send.reset()
    setFile(f)
  }

  const isWrong = !!file && !isPossible(file)
  return (
    <Modal
      title={t('card_add')}
      onClose={onClose}
      footer={
        <>
          {send.isPending ? (
            <Button
              onClick={() => {
                line.current?.abort()
                onClose()
              }}
            >
              {t('card_stop')}
            </Button>
          ) : (
            <Button onClick={onClose}>{t('cancel')}</Button>
          )}
          <Button
            variant="primary"
            disabled={!file || isWrong}
            busy={send.isPending}
            onClick={() => file && send.mutate(file, { onSuccess: onClose })}
          >
            {t(send.isPending ? 'uploading' : 'add')}
          </Button>
        </>
      }
    >
      <div className="flex flex-col gap-4">
        <p className="text-ink-2">{t('card_add_p')}</p>
        {send.isPending ? (
          <>
            <p className="font-medium break-words">{file?.name}</p>
            <p className="text-ink-2">{t('card_add_leave')}</p>
            {job && <Working job={job} />}
          </>
        ) : (
          <>
            <button
              type="button"
              onClick={() => input.current?.click()}
              className={cx(
                'flex flex-col items-center gap-2 rounded-xl border border-dashed px-4 py-7 text-ink-2 transition-colors',
                over ? 'border-accent bg-accent-soft text-ink' : 'border-line-strong hover:bg-raised',
              )}
            >
              <FileUp size={22} strokeWidth={1.6} />
              {file ? (
                <span className="text-center">
                  <span className="block font-medium break-all text-ink">{file.name}</span>
                  <span className="text-[13px] tabular-nums">{fileSize(file.size, locale)}</span>
                </span>
              ) : (
                t('card_add_drop')
              )}
            </button>
            <input
              ref={input}
              type="file"
              hidden
              onChange={(e) => {
                choose(e.target.files?.[0])
                // The same file can be chosen again.
                e.target.value = ''
              }}
            />
            {isWrong ? (
              <p role="alert" className="text-[13px] text-fault">
                {t('err_invalid_card_image')}
              </p>
            ) : (
              file && !isBare(file.name) && <p className="text-[13px] text-ink-2">{t('card_add_kept')}</p>
            )}
            <Field label={`${t('note')} (${t('optional')})`} hint={t('card_note_hint')}>
              <Input value={note} maxLength={500} onChange={(e) => setNote(e.target.value)} />
            </Field>
          </>
        )}
        <ErrorNote error={send.error} />
      </div>
    </Modal>
  )
}
