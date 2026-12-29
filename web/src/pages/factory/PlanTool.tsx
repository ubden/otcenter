import { ImagePlus, Trash2 } from 'lucide-react'
import { useEffect, useRef, useState } from 'react'
import { ApiError, api } from '../../api/client'
import { useChange } from '../../api/queries'
import type { Area } from '../../api/types'
import { useI18n } from '../../i18n'
import { Button, Confirm, cx, Field, Input, Menu } from '../../ui/base'

export const PLAN_TYPES = 'image/png,image/jpeg,image/webp'
/** Millimetres; from a cabinet door to a large hall. */
const LEAST = 500
const MOST = 100_000
/** Wide enough for the devices of a line; the user sets the real width afterwards. */
const FIRST = 4000

/** The picture behind the devices of an area, and the width it stands for. */
export function usePlanImage(area: Area | undefined) {
  const [preview, setPreview] = useState<{ area?: string; width: number }>()
  const upload = useChange(async (f: File) => {
    const picture = await createImageBitmap(f).catch(() => {
      throw new ApiError(400, 'invalid_image', '')
    })
    const width = area!.plan_width ?? FIRST
    const height = (width * picture.height) / picture.width
    return api<Area>('PUT', `/areas/${area!.id}/plan?width=${width}&height=${height}`, f)
  }, 'areas')
  const resize = useChange(
    (width: number) =>
      api('PATCH', `/areas/${area!.id}/plan`, { width, height: (width * area!.plan_height!) / area!.plan_width! }),
    'areas',
  )
  const remove = useChange(() => api('DELETE', `/areas/${area!.id}/plan`), 'areas')
  const forget = () => {
    upload.reset()
    resize.reset()
  }
  // What went wrong with one plan says nothing about the next area.
  useEffect(forget, [area?.id])
  const width = preview && preview.area === area?.id ? preview.width : (area?.plan_width ?? null)
  return {
    upload,
    remove,
    width,
    /** Shows a width on the plan without keeping it. */
    show: (width: number) => setPreview({ area: area?.id, width }),
    keep: (width: number) => {
      if (width === area?.plan_width) return setPreview(undefined)
      setPreview({ area: area?.id, width })
      resize.mutate(width, { onSettled: () => setPreview(undefined) })
    },
    error: upload.error ?? resize.error,
    forget,
  }
}

export function PlanTool({ area, image }: { area: Area; image: ReturnType<typeof usePlanImage> }) {
  const { t, error } = useI18n()
  const file = useRef<HTMLInputElement>(null)
  const [removing, setRemoving] = useState(false)
  const width = image.width ?? FIRST
  return (
    <>
      <Menu
        trigger={(open, toggle) => (
          <Button
            variant="quiet"
            aria-haspopup="true"
            aria-expanded={open}
            aria-label={t('plan_tool')}
            busy={image.upload.isPending}
            className={cx('max-sm:w-9 max-sm:px-0', open && 'bg-ink/8 text-ink')}
            onClick={toggle}
          >
            <ImagePlus size={16} />
            <span className="max-2xl:hidden">{t('plan_tool')}</span>
          </Button>
        )}
      >
        {/* biome-ignore lint/a11y/noStaticElementInteractions: keeps the menu open while its fields are used */}
        {/* biome-ignore lint/a11y/useKeyWithClickEvents: only stops a click from closing the menu */}
        <div className="flex w-72 flex-col gap-4 p-3" onClick={(e) => e.stopPropagation()}>
          {area.plan_image ? (
            <>
              <Field label={t('plan_width')} hint={t('plan_width_hint')}>
                <Meters width={width} onKeep={image.keep} />
              </Field>
              <input
                type="range"
                aria-label={t('plan_width')}
                aria-valuetext={`${width / 1000} m`}
                min={Math.log10(LEAST)}
                max={Math.log10(MOST)}
                step={0.005}
                value={Math.log10(width)}
                onChange={(e) => image.show(Math.round(10 ** Number(e.target.value) / 10) * 10)}
                onPointerUp={() => image.keep(width)}
                onKeyUp={() => image.keep(width)}
                className="-mt-1 w-full accent-ink"
              />
              <div className="flex gap-2">
                <Button className="flex-1" onClick={() => file.current?.click()}>
                  {t('plan_replace')}
                </Button>
                <Button aria-label={t('plan_remove')} title={t('plan_remove')} onClick={() => setRemoving(true)}>
                  <Trash2 size={15} />
                </Button>
              </div>
            </>
          ) : (
            <>
              <p className="text-[13px] text-ink-2">{t('plan_drop')}</p>
              <Button variant="primary" onClick={() => file.current?.click()}>
                {t('plan_upload')}
              </Button>
            </>
          )}
        </div>
      </Menu>
      <input
        ref={file}
        type="file"
        accept={PLAN_TYPES}
        aria-label={t('plan_upload')}
        className="hidden"
        onChange={(e) => {
          const f = e.target.files?.[0]
          if (f) image.upload.mutate(f)
          e.target.value = ''
        }}
      />
      {removing && (
        <Confirm
          title={t('plan_remove')}
          text={t('plan_remove_q', { name: area.name })}
          action={t('remove')}
          busy={image.remove.isPending}
          error={image.remove.error ? error(image.remove.error) : undefined}
          onClose={() => {
            image.remove.reset()
            setRemoving(false)
          }}
          onConfirm={() => image.remove.mutate(undefined, { onSuccess: () => setRemoving(false) })}
        />
      )}
    </>
  )
}

/** The width in metres, kept when the field is left. */
function Meters({ width, onKeep }: { width: number; onKeep: (mm: number) => void }) {
  const [typed, setTyped] = useState<string>()
  const keep = () => {
    const mm = Math.round(Number(typed) * 1000)
    if (mm >= LEAST && mm <= MOST) onKeep(mm)
    setTyped(undefined)
  }
  return (
    <span className="relative">
      <Input
        type="number"
        min={LEAST / 1000}
        max={MOST / 1000}
        step={0.1}
        value={typed ?? width / 1000}
        onChange={(e) => setTyped(e.target.value)}
        onBlur={keep}
        onKeyDown={(e) => e.key === 'Enter' && keep()}
        className="pr-9 tabular-nums [&::-webkit-inner-spin-button]:hidden"
      />
      <span className="pointer-events-none absolute top-1/2 right-3 -translate-y-1/2 text-ink-3">m</span>
    </span>
  )
}
