import type { ReactNode } from 'react'
import { useDevices, useLibrary } from '../../api/queries'
import type { Model } from '../../api/types'
import { useI18n } from '../../i18n'
import { type Theme, usePrefs } from '../../prefs'
import { cx, Segmented } from '../../ui/base'
import { DeviceArt } from '../../ui/device'

const THEMES: Theme[] = ['light', 'dark', 'system']

export function Look() {
  const { t } = useI18n()
  const { theme, lang, set } = usePrefs()
  const models = useOwnModels()
  return (
    <div className="flex flex-col gap-7">
      <fieldset>
        <legend className="mb-2.5 font-medium">{t('theme')}</legend>
        <div className="grid grid-cols-3 gap-3 sm:gap-4">
          {THEMES.map((x) => (
            <label key={x} className="group min-w-0 cursor-pointer">
              <input
                type="radio"
                name="theme"
                value={x}
                checked={x === theme}
                onChange={() => set({ theme: x })}
                className="peer sr-only"
              />
              <Frame on={x === theme}>
                {x === 'system' ? (
                  <>
                    <Miniature theme="light" models={models} />
                    <Miniature theme="dark" models={models} half />
                  </>
                ) : (
                  <Miniature theme={x} models={models} />
                )}
              </Frame>
              <span className={cx('mt-2 block text-center', x === theme ? 'font-medium' : 'text-ink-2')}>
                {t(`theme_${x}`)}
              </span>
            </label>
          ))}
        </div>
        <p className="mt-2.5 text-[13px] text-ink-3">{t('theme_system_p')}</p>
      </fieldset>
      <div className="flex flex-wrap items-center justify-between gap-3">
        <span className="font-medium">{t('language')}</span>
        <Segmented
          label={t('language')}
          value={lang}
          onChange={(v) => set({ lang: v })}
          options={[
            { value: 'tr', label: 'Türkçe' },
            { value: 'en', label: 'English' },
          ]}
        />
      </div>
    </div>
  )
}

/** Three different models of this plant, so that the previews show its own devices. */
function useOwnModels() {
  const devices = useDevices().data
  const { byId } = useLibrary()
  const ids = [...new Set(devices?.map((d) => d.model_id))]
  return ids.flatMap((id) => byId.get(id ?? '')?.model ?? []).slice(0, 3)
}

const Frame = ({ on, children }: { on: boolean; children: ReactNode }) => (
  <span
    className={cx(
      'relative block aspect-[16/11] overflow-hidden rounded-xl transition-shadow peer-focus-visible:outline-2 peer-focus-visible:outline-offset-4 peer-focus-visible:outline-accent',
      on ? 'ring-2 ring-accent' : 'ring-1 ring-line-strong group-hover:ring-ink-3',
    )}
  >
    {children}
  </span>
)

/** The program itself, small: navigation, the stage with devices and a list below. */
function Miniature({ theme, models, half }: { theme: 'light' | 'dark'; models: Model[]; half?: boolean }) {
  return (
    <span
      aria-hidden="true"
      data-theme={theme}
      className="absolute inset-0 flex bg-bg"
      style={half ? { clipPath: 'polygon(62% 0, 100% 0, 100% 100%, 38% 100%)' } : undefined}
    >
      <span className="flex w-[20%] flex-col gap-[7%] px-[4%] pt-[7%]">
        <span className="h-[5%] w-3/5 rounded-full bg-ink" />
        <span className="mt-[20%] h-[8%] rounded-[3px] bg-panel shadow-sm" />
        {[80, 60, 70].map((w) => (
          <span key={w} className="h-[3.5%] rounded-full bg-ink/20" style={{ width: `${w}%` }} />
        ))}
      </span>
      <span className="my-[2.5%] mr-[2.5%] flex min-w-0 flex-1 flex-col overflow-hidden rounded-md bg-sheet">
        <span
          data-theme="dark"
          className="stage flex h-[56%] items-end justify-center gap-[7%] overflow-hidden px-[6%] pb-[5%]"
        >
          {models.map((m) => (
            <DeviceArt key={m.id} model={m} fit={{ w: 34, h: 46 }} />
          ))}
        </span>
        <span className="flex flex-1 flex-col justify-evenly px-[7%]">
          {[46, 62, 38].map((w) => (
            <span key={w} className="flex items-center gap-[4%] border-b border-line pb-[3%] last:border-0">
              <span className="h-1 rounded-full bg-ink/70" style={{ width: `${w / 2}%` }} />
              <span className="h-1 rounded-full bg-ink/20" style={{ width: `${w}%` }} />
            </span>
          ))}
        </span>
      </span>
    </span>
  )
}
