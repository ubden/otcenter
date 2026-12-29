import { useI18n } from '../../../i18n'
import type { Still } from './usePicture'

/** The last picture of a session that is over, plainly not a live one. */
export function StillPicture({ still, dated }: { still: Still; dated: boolean }) {
  const { t, when } = useI18n()
  return (
    <>
      <canvas
        ref={(el) => {
          if (!el) return
          el.width = still.picture.width
          el.height = still.picture.height
          el.getContext('2d')?.drawImage(still.picture, 0, 0)
        }}
        className="absolute inset-0 size-full object-contain opacity-35 grayscale"
      />
      {dated && (
        <p className="absolute inset-x-0 bottom-3 mx-auto w-fit max-w-[calc(100%-1rem)] rounded-full bg-panel/90 px-3.5 py-1.5 text-center text-[13px] text-ink-2">
          {t('screen_still', { t: when(still.at) })}
        </p>
      )}
    </>
  )
}
