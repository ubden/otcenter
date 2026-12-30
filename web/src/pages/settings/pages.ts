import {
  Cable,
  CircleUser,
  CopyCheck,
  FlaskConical,
  HardDriveDownload,
  Info,
  KeyRound,
  type LucideIcon,
  MonitorPlay,
  Network,
  SunMoon,
  Users,
} from 'lucide-react'
import { type ComponentType, lazy } from 'react'
import type { Role } from '../../api/types'
import type { Key } from '../../i18n'
import { MAKER } from './maker'

export type PageId =
  | 'gorunum'
  | 'hesap'
  | 'yedekleme'
  | 'ikinci-kopya'
  | 'kurtarma'
  | 'ag'
  | 'kullanicilar'
  | 'kopruler'
  | 'ekranlar'
  | 'demo'
  | 'hakkinda'

export interface SettingsEntry {
  /** Its name in the address, and that of its unsaved changes. */
  id: PageId
  title: Key
  /** The sentence below the title. */
  text: Key
  /** Other words by which people look for it. */
  words: Key
  /** A name by which it is found in every language. */
  also?: string
  icon: LucideIcon
  /** The least that somebody has to be to open it. */
  role?: Role
  load: () => Promise<{ default: ComponentType }>
  Content: ComponentType
}

/** The content comes with the first visit, or a moment earlier when the pointer comes near. */
const from = (load: SettingsEntry['load']) => ({ load, Content: lazy(load) })

const PAGES: Record<PageId, Omit<SettingsEntry, 'id'>> = {
  gorunum: {
    title: 'set_look',
    text: 'set_look_p',
    words: 'find_look',
    icon: SunMoon,
    ...from(() => import('./Look').then((m) => ({ default: m.Look }))),
  },
  hesap: {
    title: 'set_account',
    text: 'set_account_p',
    words: 'find_account',
    icon: CircleUser,
    ...from(() => import('./Account').then((m) => ({ default: m.Account }))),
  },
  yedekleme: {
    title: 'set_backups',
    text: 'set_backups_p',
    words: 'find_backups',
    icon: HardDriveDownload,
    role: 'admin',
    ...from(() => import('./Policies').then((m) => ({ default: m.Backups }))),
  },
  'ikinci-kopya': {
    title: 'set_copies',
    text: 'set_copies_p',
    words: 'find_copies',
    icon: CopyCheck,
    role: 'engineer',
    ...from(() => import('./Copies').then((m) => ({ default: m.Copies }))),
  },
  kurtarma: {
    title: 'set_recovery',
    text: 'recovery_new_p',
    words: 'find_recovery',
    icon: KeyRound,
    role: 'admin',
    ...from(() => import('./Recovery').then((m) => ({ default: m.Recovery }))),
  },
  ag: {
    title: 'set_network',
    text: 'network_p',
    words: 'find_network',
    icon: Network,
    role: 'admin',
    ...from(() => import('./Network').then((m) => ({ default: m.Network }))),
  },
  kullanicilar: {
    title: 'set_users',
    text: 'set_users_p',
    words: 'find_users',
    icon: Users,
    role: 'admin',
    ...from(() => import('./Users').then((m) => ({ default: m.Users }))),
  },
  kopruler: {
    title: 'bridges',
    text: 'bridges_p',
    words: 'find_bridges',
    icon: Cable,
    role: 'admin',
    ...from(() => import('./Bridges').then((m) => ({ default: m.Bridges }))),
  },
  ekranlar: {
    title: 'set_screens',
    text: 'set_screens_p',
    words: 'find_screens',
    icon: MonitorPlay,
    role: 'admin',
    ...from(() => import('./Policies').then((m) => ({ default: m.Screens }))),
  },
  demo: {
    title: 'set_demo',
    text: 'demo_p',
    words: 'find_demo',
    icon: FlaskConical,
    role: 'engineer',
    ...from(() => import('./Demo').then((m) => ({ default: m.Demo }))),
  },
  hakkinda: {
    title: 'set_about',
    text: 'set_about_p',
    words: 'find_about',
    also: MAKER.name,
    icon: Info,
    ...from(() => import('./About').then((m) => ({ default: m.About }))),
  },
}

/** How the pages stand together, on the start page and in the list beside each of them. */
const GROUPS: { title: Key; ids: PageId[] }[] = [
  { title: 'set_g_own', ids: ['gorunum', 'hesap'] },
  { title: 'set_g_backups', ids: ['yedekleme', 'ikinci-kopya', 'kurtarma'] },
  { title: 'set_g_access', ids: ['ag', 'kullanicilar', 'kopruler', 'ekranlar'] },
  { title: 'set_g_system', ids: ['demo', 'hakkinda'] },
]

export interface Group {
  title: Key
  pages: SettingsEntry[]
}

export const pageOf = (id: PageId): SettingsEntry => ({ id, ...PAGES[id] })

/** The groups with the pages that somebody may open; a group without any is left out. */
export const groupsFor = (may: (role: Role) => boolean): Group[] =>
  GROUPS.map(({ title, ids }) => ({
    title,
    pages: ids.map(pageOf).filter(({ role }) => !role || may(role)),
  })).filter((g) => g.pages.length)

export const isPage = (id: string | undefined): id is PageId => !!id && Object.hasOwn(PAGES, id)

export const addressOf = (id: PageId) => `/ayarlar/${id}`

/** Where an address of the time leads when all of this was one page, such as `/ayarlar#ag`. */
export const movedTo = (hash: string) => {
  const id = hash.replace(/^#/, '')
  return isPage(id) ? addressOf(id) : undefined
}
