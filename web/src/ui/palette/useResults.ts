import {
  Bell,
  Factory,
  HardDriveDownload,
  Languages,
  LayoutDashboard,
  Library,
  type LucideIcon,
  Monitor,
  Plus,
  RefreshCw,
  ScrollText,
  Server,
  Settings,
  SunMoon,
} from 'lucide-react'
import { useCallback, useMemo } from 'react'
import { useNavigate } from 'react-router'
import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { api } from '../../api/client'
import { type Entry, fullName, queryClient, useAreas, useCan, useLibrary, useStatuses } from '../../api/queries'
import type { Area, DeviceStatus } from '../../api/types'
import { type Key, useI18n } from '../../i18n'
import { hasScreen } from '../../pages/device/ScreenTab'
import { type Known, type Row, useFound, useKnown, withState } from '../../pages/devices/rows'
import { within } from '../../pages/factory/areas'
import { asked } from '../../pages/library/search'
import { addressOf } from '../../pages/settings/pages'
import { useGroups } from '../../pages/settings/useGroups'
import { usePrefs } from '../../prefs'
import { fold, matches } from '../../text'
import { alarming, shown } from '../attention'
import { useToasts } from '../Toasts'
import { closeness, isMeant } from './pieces'

export interface Found {
  /** Also the name under which it is remembered. */
  id: string
  title: string
  sub: string
  /** Other words by which a page is found. */
  words?: string
  icon?: LucideIcon
  device?: Known
  area?: { area: Area; devices: Known[] }
  entry?: Entry
  run: () => void
}

/** What was found, with the state in which it is now. */
export interface Result extends Found {
  device?: Row
  area?: { area: Area; devices: Row[] }
}

interface Group<R> {
  name: Key
  list: R[]
}

const KEPT = 6
/** Always the same, so that nothing is looked for again because of it. */
const NOBODY: Known[] = []

/** What was opened last from here, newest first. */
export const useRecent = create<{ ids: string[]; add: (id: string) => void }>()(
  persist(
    (set) => ({
      ids: [],
      add: (id) => set((old) => ({ ids: [id, ...old.ids.filter((x) => x !== id)].slice(0, KEPT) })),
    }),
    { name: 'otcenter-recent' },
  ),
)

const PAGES: [string, Key, LucideIcon][] = [
  ['/', 'nav_overview', LayoutDashboard],
  ['/fabrika', 'nav_factory', Factory],
  ['/cihazlar', 'nav_devices', Server],
  ['/kutuphane', 'nav_library', Library],
  ['/olaylar', 'nav_events', Bell],
  ['/denetim', 'nav_audit', ScrollText],
  ['/ayarlar', 'nav_settings', Settings],
]

/** What can be done with one device from here, as far as the role and the device allow it. */
export function useDeviceCommands() {
  const { t, error } = useI18n()
  const go = useNavigate()
  const toast = useToasts((s) => s.show)
  const operator = useCan('operator')
  return useMemo(
    () => (r: Known) => {
      const { d } = r
      const to = `/cihaz/${d.id}`
      const failed = (e: unknown) => toast({ title: d.name, text: error(e), to, mark: 'warning' }, 8000)
      const command = (kind: string, label: Key, icon: LucideIcon, run: () => void): Found => ({
        id: `${kind}:${d.id}`,
        title: `${t(label)}: ${d.name}`,
        sub: r.area,
        icon,
        device: r,
        run,
      })
      const list: Found[] = []
      if (hasScreen(r.entry)) list.push(command('screen', 'look_screen', Monitor, () => go(`${to}/ekran`)))
      if (operator && d.driver && d.host)
        list.push(
          command('check', 'check_now', RefreshCw, () =>
            api<DeviceStatus>('POST', `/devices/${d.id}/check`).then((s) => {
              for (const key of ['status', 'samples']) queryClient.invalidateQueries({ queryKey: [key] })
              const c = shown(d, s)
              toast({ title: d.name, text: t(`c_${c}`), to, mark: c })
            }, failed),
          ),
        )
      if (operator && r.reads && !r.job)
        list.push(
          command('backup', 'backup_now', HardDriveDownload, () =>
            api('POST', `/devices/${d.id}/backup`, {}).then(() => {
              queryClient.invalidateQueries({ queryKey: ['jobs'] })
              toast({ title: d.name, text: t('backup_running'), to: `${to}?sekme=history` })
            }, failed),
          ),
        )
      return list
    },
    [t, error, go, toast, operator],
  )
}

/**
 * Everything the search finds, in groups; without a query what was used last and what needs somebody.
 * What a device is called and where it is decides whether it is found, so a new state only changes
 * the lines that are shown.
 */
export function useResults(query: string, onAdd: () => void) {
  const { t, lang, locale } = useI18n()
  const go = useNavigate()
  const engineer = useCan('engineer')
  const admin = useCan('admin')
  const recent = useRecent((s) => s.ids)
  const q = query.trim()
  const { rows, ready, error } = useKnown()
  const statuses = useStatuses()
  const everything = useMemo(() => {
    const order = new Intl.Collator(locale, { numeric: true })
    return rows.toSorted((a, b) => order.compare(a.d.name, b.d.name))
  }, [rows, locale])
  const found = useFound(q, everything)
  const urgent = useMemo(
    () => (q ? NOBODY : everything.filter((r) => alarming(shown(r.d, statuses.get(r.d.id))))),
    [q, everything, statuses],
  )
  const areas = useAreas().data
  const lib = useLibrary()
  const commandsOf = useDeviceCommands()
  const settings = useGroups()

  /** The closest first. Each title is looked at once: while sorting it would be thousands of times. */
  const near = useCallback(
    (list: Found[]) =>
      list
        .map((x) => ({ x, by: closeness(x.title, q) }))
        .sort((a, b) => a.by - b.by)
        .map(({ x }) => x),
    [q],
  )
  const model = useCallback(
    (e: Entry): Found => ({
      id: `model:${e.model.id}`,
      title: fullName(e),
      sub: [e.family.name, e.model.order_code].filter(Boolean).join(' · '),
      entry: e,
      run: () => go(`/kutuphane?model=${e.model.id}`),
    }),
    [go],
  )
  // Apart from the rest, which is looked for again when a device changes.
  const inLibrary = useMemo(
    () => (q ? near(lib.entries.filter(asked(q)).map(model)).slice(0, 6) : []),
    [q, lib, near, model],
  )

  const known = useMemo(() => {
    const device = (r: Known): Found => ({
      id: `device:${r.d.id}`,
      title: r.d.name,
      sub: [r.area, r.d.asset_tag, r.address].filter(Boolean).join(' · '),
      device: r,
      run: () => go(`/cihaz/${r.d.id}`),
    })
    const area = (a: Area): Found => {
      const inside = within(areas ?? [], a.id)
      const devices = everything.filter((r) => inside.has(r.d.area_id))
      return {
        id: `area:${a.id}`,
        title: a.name,
        sub: t('overview_n_devices', { n: devices.length }),
        area: { area: a, devices },
        run: () => go(`/fabrika?bolum=${a.id}`),
      }
    }
    const pages = PAGES.filter(([to]) => to !== '/denetim' || admin).map(
      ([to, name, icon]): Found => ({ id: `page:${to}`, title: t(name), sub: '', icon, run: () => go(to) }),
    )
    // Only shown when somebody looks for them; the page with all of them stands among the others.
    const inSettings = settings.flatMap((g) =>
      g.pages.map((p): Found => {
        const to = addressOf(p.id)
        return {
          id: `page:${to}`,
          title: t(p.title),
          sub: t('nav_settings'),
          words: `${t(p.words)} ${p.also ?? ''}`,
          icon: p.icon,
          run: () => go(to),
        }
      }),
    )
    const dark = document.documentElement.dataset.theme === 'dark'
    const actions: Found[] = [
      ...(engineer ? [{ id: 'add', title: t('add_device'), sub: t('pal_add_p'), icon: Plus, run: onAdd }] : []),
      {
        id: 'theme',
        title: t('pal_theme'),
        sub: t(dark ? 'pal_theme_light' : 'pal_theme_dark'),
        icon: SunMoon,
        run: () => usePrefs.getState().set({ theme: dark ? 'light' : 'dark' }),
      },
      {
        id: 'language',
        title: t('pal_language'),
        sub: lang === 'tr' ? 'English' : 'Türkçe',
        icon: Languages,
        run: () => usePrefs.getState().set({ lang: lang === 'tr' ? 'en' : 'tr' }),
      },
    ]
    return { device, area, pages, inSettings, actions }
  }, [everything, areas, t, lang, go, engineer, admin, onAdd, settings])

  const groups = useMemo((): Group<Found>[] => {
    const { device, area, pages, inSettings, actions } = known
    if (!q) {
      const last = recent.flatMap((id): Found[] => {
        const key = id.slice(id.indexOf(':') + 1)
        const r = everything.find((x) => x.d.id === key)
        if (r) return id.startsWith('device:') ? [device(r)] : commandsOf(r).filter((x) => x.id === id)
        const a = id.startsWith('area:') && areas?.find((x) => x.id === key)
        if (a) return [area(a)]
        const e = id.startsWith('model:') && lib.byId.get(key)
        if (e) return [model(e)]
        return [...pages, ...inSettings, ...actions].filter((x) => x.id === id)
      })
      const rest = (list: Found[]) => list.filter((x) => !last.some((y) => y.id === x.id))
      const calm = everything.filter((r) => !urgent.includes(r))
      return [
        { name: 'pal_recent', list: last },
        { name: 'overview_attention', list: rest(urgent.map(device)).slice(0, 5) },
        // Somebody who opens this for the first time sees what it can find.
        { name: 'nav_devices', list: last.length ? [] : calm.slice(0, 5).map(device) },
        { name: 'pal_actions', list: rest(actions) },
        { name: 'pal_pages', list: rest(pages) },
      ]
    }
    const words = fold(q).split(/\s+/)
    const commands = everything
      .flatMap(commandsOf)
      .filter((x) => matches(q, x.title))
      // A name alone finds the device; its commands follow when it is the only one, or when one was typed.
      .filter((x) => found.length <= 2 || words.some((w) => fold(x.title.split(':')[0]!).includes(w)))
    return [
      { name: 'nav_devices', list: near(found.map(device)).slice(0, 8) },
      { name: 'areas', list: near((areas ?? []).filter((a) => matches(q, a.name)).map(area)).slice(0, 4) },
      {
        name: 'pal_actions',
        list: near([...actions.filter((x) => matches(q, x.title, x.sub)), ...commands]).slice(0, 6),
      },
      {
        name: 'pal_pages',
        list: near([...pages, ...inSettings].filter((x) => isMeant(q, x.title, x.words))).slice(0, 6),
      },
      { name: 'nav_library', list: inLibrary },
    ]
  }, [q, known, everything, found, urgent, areas, lib, inLibrary, near, model, recent, commandsOf])

  const now = useMemo(() => {
    const state = (r: Known) => withState(r, statuses)
    return groups
      .filter((g) => g.list.length)
      .map(
        ({ name, list }): Group<Result> => ({
          name,
          list: list.map((x) => ({
            ...x,
            device: x.device && state(x.device),
            area: x.area && { ...x.area, devices: x.area.devices.map(state) },
          })),
        }),
      )
  }, [groups, statuses])
  return { groups: now, ready, error }
}
