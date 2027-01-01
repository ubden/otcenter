import { QueryClient, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useCallback, useMemo } from 'react'
import { useI18n } from '../i18n'
import type { Lang } from '../prefs'
import { ApiError, api } from './client'
import { indexed } from './indexed'
import { keptJobs, keptStates } from './kept'
import { type Entry, inLanguage } from './names'
import type {
  Account,
  AppState,
  Area,
  AuditCheck,
  BackupPolicy,
  BackupState,
  Bridge,
  ComparedFile,
  DemoDevice,
  Device,
  DeviceScreen,
  DeviceStatus,
  DriverInfo,
  EventPage,
  Job,
  LibraryData,
  NetworkState,
  Placement,
  Role,
  Sample,
  ScreenPolicy,
  TextView,
  Update,
  Version,
  VersionDetail,
  Watch,
} from './types'

export { type Entry, familyName, fullName } from './names'

/**
 * The server is in the plant, often on this very computer. What the browser says about the network, for
 * instance that the cable is out, does not count: the server is asked all the same.
 */
const networkMode = 'always'

export const queryClient = new QueryClient({
  defaultOptions: {
    mutations: { networkMode },
    queries: {
      networkMode,
      staleTime: 30_000,
      refetchOnWindowFocus: false,
      retry: (count, e) => count < 2 && e instanceof ApiError && (e.status === 0 || e.status >= 500),
    },
  },
})

const load =
  <T>(path: string) =>
  () =>
    api<T>('GET', path)

let born: string | undefined
/** The version of the server that this window was loaded from: the one in its first answer. */
export const bornWith = () => born
const loadState = async () => {
  const state = await load<AppState>('/state')()
  born ??= state.version
  return state
}
export const useAppState = () => useQuery({ queryKey: ['state'], queryFn: loadState, staleTime: 0 })
/** The server runs on Linux or on a Mac, as its folder for backups shows. */
export const useIsUnix = () => {
  const state = useAppState().data
  return !!(state?.storage ?? state?.suggested_storage)?.startsWith('/')
}
export const useAreas = () => useQuery({ queryKey: ['areas'], queryFn: load<Area[]>('/areas') })
export const useDevices = () => useQuery({ queryKey: ['devices'], queryFn: load<Device[]>('/devices') })
export const usePlacements = () => useQuery({ queryKey: ['placements'], queryFn: load<Placement[]>('/placements') })
export const useDrivers = () =>
  useQuery({ queryKey: ['drivers'], queryFn: load<DriverInfo[]>('/drivers'), staleTime: Infinity })
/** Names of the file formats by their id. */
export const useFormats = () =>
  useQuery({ queryKey: ['formats'], queryFn: load<Record<string, string>>('/formats'), staleTime: Infinity })
export const useUsers = () => useQuery({ queryKey: ['users'], queryFn: load<Account[]>('/users') })
export const useDemo = () => useQuery({ queryKey: ['demo'], queryFn: load<DemoDevice[]>('/demo') })
export const useAuditCheck = () =>
  useQuery({ queryKey: ['audit', 'verify'], queryFn: load<AuditCheck>('/audit/verify'), staleTime: 0 })

export const useEvents = (device?: string, limit = 200) =>
  useQuery({
    queryKey: ['events', device ?? 'all', limit],
    queryFn: load<EventPage>(`/events?limit=${limit}${device ? `&device=${device}` : ''}`),
    select: (page) => page.events,
  })

export const useSamples = (device: string, hours: number) =>
  useQuery({
    queryKey: ['samples', device, hours],
    queryFn: load<Sample[]>(`/devices/${device}/samples?hours=${hours}`),
    refetchInterval: 15_000,
  })

const loadStatuses = () => keptStates.load(load<DeviceStatus[]>('/status'))
export const useStatusList = () => useQuery({ queryKey: ['status'], queryFn: loadStatuses })
const statusIndex = indexed((s: DeviceStatus) => s.device_id)
export const useStatuses = () => statusIndex(useStatusList().data)
/** The state of one device. What asks for it is not drawn again when another device speaks. */
export const useStatus = (id: string | undefined) =>
  useQuery({
    queryKey: ['status'],
    queryFn: loadStatuses,
    select: (list) => list.find((s) => s.device_id === id) ?? null,
  }).data ?? undefined
/**
 * What `choose` makes of the states of all devices. Who asks for it is drawn again only when that is
 * something else, so it should answer with the same objects as long as it can.
 */
export const useOfStatuses = <T>(choose: (statuses: Map<string, DeviceStatus>) => T): T | undefined => {
  const select = useCallback((list: DeviceStatus[]) => choose(statusIndex(list)), [choose])
  return useQuery<DeviceStatus[], Error, T>({ queryKey: ['status'], queryFn: loadStatuses, select }).data
}

/** The ways to devices that are lost now, named as in the events about them. */
export const useLostWays = () => useQuery({ queryKey: ['ways'], queryFn: load<string[]>('/ways') })

/** The list itself, for places that have to tell "no backup" from "not known yet". */
export const useBackupList = () => useQuery({ queryKey: ['backups'], queryFn: load<BackupState[]>('/backups') })
const backupIndex = indexed((b: BackupState) => b.device_id)
export const useBackups = () => backupIndex(useBackupList().data)
export const useBackupPolicy = () =>
  useQuery({ queryKey: ['backup-policy'], queryFn: load<BackupPolicy>('/backups/policy') })
export const useJobs = () => useQuery({ queryKey: ['jobs'], queryFn: () => keptJobs.load(load<Job[]>('/jobs')) })
/** Shows a job that was just ordered before the server speaks of it. */
export const addJob = (job: Job) => queryClient.setQueryData<Job[]>(['jobs'], (old) => keptJobs.add(old, job))
/** The backup of a device that is waiting or running. Work with its memory card is something else. */
export const useBackupJob = (device: string) =>
  useJobs().data?.find((j) => j.kind === 'backup' && j.device_id === device && !j.finished_at)
export const useWatches = () => useQuery({ queryKey: ['watches'], queryFn: load<Watch[]>('/watches') })
export const useBridges = () => useQuery({ queryKey: ['bridges'], queryFn: load<Bridge[]>('/bridges') })
export const useNetwork = () => useQuery({ queryKey: ['network'], queryFn: load<NetworkState>('/network') })
/** What is known about new versions. Only engineers and administrators may ask, so `on` says whether to. */
export const useUpdate = (on: boolean, follow = false) =>
  useQuery({
    queryKey: ['update'],
    queryFn: load<Update>('/update'),
    enabled: on,
    // Every step comes live too. This is for the one that was faster than the answer to the order.
    refetchInterval: ({ state: { data } }) =>
      follow && data && data.state !== 'idle' && data.state !== 'ready' ? 5000 : false,
  })
export const useScreen = (device: string) =>
  useQuery({ queryKey: ['screen', device], queryFn: load<DeviceScreen>(`/devices/${device}/screen`) })
export const useScreenPolicy = () =>
  useQuery({ queryKey: ['screen-policy'], queryFn: load<ScreenPolicy>('/screens/policy') })
export const useVersions = (device: string) =>
  useQuery({ queryKey: ['versions', device], queryFn: load<Version[]>(`/devices/${device}/versions`) })
export const useVersion = (id: string | undefined) =>
  useQuery({ queryKey: ['version', id], queryFn: load<VersionDetail>(`/versions/${id}`), enabled: !!id })

/** Two stored versions never change, so neither does their difference. */
export const useCompared = (id: string, older: string | undefined) =>
  useQuery({
    queryKey: ['compared', id, older],
    queryFn: load<ComparedFile[]>(`/versions/${id}/compare/${older}`),
    enabled: !!older,
    staleTime: Infinity,
  })
export const useVersionText = (id: string, q: { file: string; path: string; older?: string; full: boolean }) =>
  useQuery({
    queryKey: ['version-text', id, q],
    queryFn: load<TextView>(
      `/versions/${id}/text?${new URLSearchParams({
        file: q.file,
        path: q.path,
        full: String(q.full),
        ...(q.older ? { older: q.older } : {}),
      })}`,
    ),
    staleTime: Infinity,
  })

function sorted(data: LibraryData | undefined, lang: Lang) {
  const vendors = (data?.vendors ?? []).map((v) => inLanguage(v, lang))
  const entries: Entry[] = vendors.flatMap((v) =>
    v.families.flatMap((family) => family.models.map((model) => ({ vendor: v.vendor, family, model }))),
  )
  return { vendors, entries, byId: new Map(entries.map((e) => [e.model.id, e])) }
}

let last: { data: LibraryData | undefined; lang: Lang; index: ReturnType<typeof sorted> } | undefined
/** Every device on a page asks for the library, so it is sorted once for all of them. */
function sortedOnce(data: LibraryData | undefined, lang: Lang) {
  if (!last || last.data !== data || last.lang !== lang) last = { data, lang, index: sorted(data, lang) }
  return last.index
}

/** The library with an index by model id. */
export function useLibrary() {
  const { lang } = useI18n()
  const { data, error } = useQuery({
    queryKey: ['library'],
    queryFn: load<LibraryData>('/library'),
    staleTime: Infinity,
  })
  const index = sortedOnce(data, lang)
  return useMemo(() => ({ ready: !!data, error, ...index }), [data, error, index])
}

/** A change on the server that refreshes the named queries afterwards. */
export function useChange<In, Out = void>(run: (input: In) => Promise<Out>, ...refresh: string[]) {
  const client = useQueryClient()
  return useMutation({
    mutationFn: run,
    onSuccess: () => Promise.all(refresh.map((key) => client.invalidateQueries({ queryKey: [key] }))),
  })
}

/** Begins work that takes a while, and follows it. */
export function useOrder<In>(order: (input: In) => Promise<Job>) {
  const start = useMutation({
    mutationFn: order,
    onSuccess: (job) => addJob(job),
  })
  const job = useJobs().data?.find((j) => j.id === start.data?.id) ?? start.data
  return { start, job }
}

/** Asks again for everything that could not be read. */
export function useRetry() {
  const client = useQueryClient()
  return () => client.refetchQueries({ predicate: (q) => q.state.status === 'error' })
}

const RANK: Role[] = ['viewer', 'operator', 'engineer', 'admin']

/** Whether the signed-in user has at least this role. The server checks again. */
export function useCan(role: Role) {
  const mine = useAppState().data?.user?.role
  return !!mine && RANK.indexOf(mine) >= RANK.indexOf(role)
}
