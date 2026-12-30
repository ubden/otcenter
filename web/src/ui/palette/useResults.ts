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
import { type Entry, fullName, queryClient, useAreas, useCan, useLibrary } from '../../api/queries'
import type { Area, DeviceStatus } from '../../api/types'
import { type Key, useI18n } from '../../i18n'
import { hasScreen } from '../../pages/device/ScreenTab'
import { type Row as Device, useRows } from '../../pages/devices/rows'
import { within } from '../../pages/factory/areas'
import { asked } from '../../pages/library/search'
import { addressOf } from '../../pages/settings/pages'
import { useGroups } from '../../pages/settings/useGroups'
import { usePrefs } from '../../prefs'
import { fold, matches } from '../../text'
import { alarming, shown } from '../attention'
import { useToasts } from '../Toasts'
import { closeness, isMeant } from './pieces'

export interface Result {
  /** Also the name under which it is remembered. */
  id: string
  title: string
  sub: string
  /** Other words by which a page is found. */
  words?: string
  icon?: LucideIcon
  device?: Device
  area?: { area: Area; devices: Device[] }
  entry?: Entry
  run: () => void
}

export interface Group {
  name: Key
  list: Result[]
}

const KEPT = 6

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

const ALL = { q: '', condition: '', area: '', vendor: '', sort: 'name' }

/** What can be done with one device from here, as far as the role and the device allow it. */
export function useDeviceCommands() {
  const { t, error } = useI18n()
  const go = useNavigate()
  const toast = useToasts((s) => s.show)
  const operator = useCan('operator')
  return useMemo(
    () => (r: Device) => {
      const { d } = r
      const to = `/cihaz/${d.id}`
      const failed = (e: unknown) => toast({ title: d.name, text: error(e), to, mark: 'warning' }, 8000)
      const command = (kind: string, label: Key, icon: LucideIcon, run: () => void): Result => ({
        id: `${kind}:${d.id}`,
        title: `${t(label)}: ${d.name}`,
        sub: r.area,
        icon,
        device: r,
        run,
      })
      const list: Result[] = []
      if (hasScreen(r.entry)) list.push(command('screen', 'look_screen', Monitor, () => go(`${to}/ekran`)))
      if (operator && r.c !== 'none')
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

/** Everything the search finds, in groups; without a query what was used last and what needs somebody. */
export function useResults(query: string, onAdd: () => void) {
  const { t, lang } = useI18n()
  const go = useNavigate()
  const engineer = useCan('engineer')
  const admin = useCan('admin')
  const recent = useRecent((s) => s.ids)
  const q = query.trim()
  const everything = useRows(ALL)
  const found = useRows({ ...ALL, q })
  const areas = useAreas().data
  const lib = useLibrary()
  const commandsOf = useDeviceCommands()
  const settings = useGroups()

  /** The closest first. Each title is looked at once: while sorting it would be thousands of times. */
  const near = useCallback(
    (list: Result[]) =>
      list
        .map((x) => ({ x, by: closeness(x.title, q) }))
        .sort((a, b) => a.by - b.by)
        .map(({ x }) => x),
    [q],
  )
  const model = useCallback(
    (e: Entry): Result => ({
      id: `model:${e.model.id}`,
      title: fullName(e),
      sub: [e.family.name, e.model.order_code].filter(Boolean).join(' · '),
      entry: e,
      run: () => go(`/kutuphane?model=${e.model.id}`),
    }),
    [go],
  )
  // Apart from the rest, which is asked for again whenever a device speaks.
  const inLibrary = useMemo(
    () => (q ? near(lib.entries.filter(asked(q)).map(model)).slice(0, 6) : []),
    [q, lib, near, model],
  )

  const known = useMemo(() => {
    const device = (r: Device): Result => ({
      id: `device:${r.d.id}`,
      title: r.d.name,
      sub: [r.area, r.d.asset_tag, r.address].filter(Boolean).join(' · '),
      device: r,
      run: () => go(`/cihaz/${r.d.id}`),
    })
    const area = (a: Area): Result => {
      const inside = within(areas ?? [], a.id)
      const devices = everything.rows.filter((r) => inside.has(r.d.area_id))
      return {
        id: `area:${a.id}`,
        title: a.name,
        sub: t('overview_n_devices', { n: devices.length }),
        area: { area: a, devices },
        run: () => go(`/fabrika?bolum=${a.id}`),
      }
    }
    const pages = PAGES.filter(([to]) => to !== '/denetim' || admin).map(
      ([to, name, icon]): Result => ({ id: `page:${to}`, title: t(name), sub: '', icon, run: () => go(to) }),
    )
    // Only shown when somebody looks for them; the page with all of them stands among the others.
    const inSettings = settings.flatMap((g) =>
      g.pages.map((p): Result => {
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
    const actions: Result[] = [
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
  }, [everything.rows, areas, t, lang, go, engineer, admin, onAdd, settings])

  const groups = useMemo((): Group[] => {
    const { device, area, pages, inSettings, actions } = known
    if (!q) {
      const last = recent.flatMap((id): Result[] => {
        const key = id.slice(id.indexOf(':') + 1)
        const r = everything.rows.find((x) => x.d.id === key)
        if (r) return id.startsWith('device:') ? [device(r)] : commandsOf(r).filter((x) => x.id === id)
        const a = id.startsWith('area:') && areas?.find((x) => x.id === key)
        if (a) return [area(a)]
        const e = id.startsWith('model:') && lib.byId.get(key)
        if (e) return [model(e)]
        return [...pages, ...inSettings, ...actions].filter((x) => x.id === id)
      })
      const rest = (list: Result[]) => list.filter((x) => !last.some((y) => y.id === x.id))
      const urgent = (r: Device) => alarming(r.c)
      const calm = everything.rows.filter((r) => !urgent(r))
      return [
        { name: 'pal_recent', list: last },
        { name: 'overview_attention', list: rest(everything.rows.filter(urgent).map(device)).slice(0, 5) },
        // Somebody who opens this for the first time sees what it can find.
        { name: 'nav_devices', list: last.length ? [] : calm.slice(0, 5).map(device) },
        { name: 'pal_actions', list: rest(actions) },
        { name: 'pal_pages', list: rest(pages) },
      ]
    }
    const words = fold(q).split(/\s+/)
    const commands = everything.rows
      .flatMap(commandsOf)
      .filter((x) => matches(q, x.title))
      // A name alone finds the device; its commands follow when it is the only one, or when one was typed.
      .filter((x) => found.rows.length <= 2 || words.some((w) => fold(x.title.split(':')[0]!).includes(w)))
    return [
      { name: 'nav_devices', list: near(found.rows.map(device)).slice(0, 8) },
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
  }, [q, known, everything.rows, found.rows, areas, lib, inLibrary, near, model, recent, commandsOf])

  return { groups: groups.filter((g) => g.list.length), ready: everything.ready, error: everything.error }
}
