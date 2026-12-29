import { QueryClient, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useMemo } from 'react'
import { useI18n } from '../i18n'
import { ApiError, api } from './client'
import type { Entry } from './names'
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
  Event,
  Job,
  LibraryData,
  NetworkState,
  Placement,
  Role,
  Sample,
  ScreenPolicy,
  TextView,
  Version,
  VersionDetail,
  Watch,
} from './types'

export { type Entry, familyName, fullName } from './names'

export const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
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

export const useAppState = () => useQuery({ queryKey: ['state'], queryFn: load<AppState>('/state'), staleTime: 0 })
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
    queryFn: load<Event[]>(`/events?limit=${limit}${device ? `&device=${device}` : ''}`),
  })

export const useSamples = (device: string, hours: number) =>
  useQuery({
    queryKey: ['samples', device, hours],
    queryFn: load<Sample[]>(`/devices/${device}/samples?hours=${hours}`),
    refetchInterval: 15_000,
  })

export const useStatusList = () => useQuery({ queryKey: ['status'], queryFn: load<DeviceStatus[]>('/status') })
export const useStatuses = () => {
  const { data } = useStatusList()
  return useMemo(() => new Map((data ?? []).map((s) => [s.device_id, s])), [data])
}

/** The list itself, for places that have to tell "no backup" from "not known yet". */
export const useBackupList = () => useQuery({ queryKey: ['backups'], queryFn: load<BackupState[]>('/backups') })
export const useBackups = () => {
  const { data } = useBackupList()
  return useMemo(() => new Map((data ?? []).map((b) => [b.device_id, b])), [data])
}
export const useBackupPolicy = () =>
  useQuery({ queryKey: ['backup-policy'], queryFn: load<BackupPolicy>('/backups/policy') })
export const useJobs = () => useQuery({ queryKey: ['jobs'], queryFn: load<Job[]>('/jobs') })
/** The backup of a device that is waiting or running. Work with its memory card is something else. */
export const useBackupJob = (device: string) =>
  useJobs().data?.find((j) => j.kind === 'backup' && j.device_id === device && !j.finished_at)
export const useWatches = () => useQuery({ queryKey: ['watches'], queryFn: load<Watch[]>('/watches') })
export const useBridges = () => useQuery({ queryKey: ['bridges'], queryFn: load<Bridge[]>('/bridges') })
export const useNetwork = () => useQuery({ queryKey: ['network'], queryFn: load<NetworkState>('/network') })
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

function sorted(data: LibraryData | undefined, other: string) {
  // The stand-ins carry a word in place of a brand, in one language.
  const vendors = (data?.vendors ?? []).map((v) =>
    v.vendor.id === 'generic' ? { ...v, vendor: { ...v.vendor, name: other } } : v,
  )
  const entries: Entry[] = vendors.flatMap((v) =>
    v.families.flatMap((family) => family.models.map((model) => ({ vendor: v.vendor, family, model }))),
  )
  return { vendors, entries, byId: new Map(entries.map((e) => [e.model.id, e])) }
}

let last: { data: LibraryData | undefined; other: string; index: ReturnType<typeof sorted> } | undefined
/** Every device on a page asks for the library, so it is sorted once for all of them. */
function indexed(data: LibraryData | undefined, other: string) {
  if (!last || last.data !== data || last.other !== other) last = { data, other, index: sorted(data, other) }
  return last.index
}

/** The library with an index by model id. */
export function useLibrary() {
  const { t } = useI18n()
  const { data, error } = useQuery({
    queryKey: ['library'],
    queryFn: load<LibraryData>('/library'),
    staleTime: Infinity,
  })
  const index = indexed(data, t('brand_other'))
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
    onSuccess: (job) =>
      // A live message may have been faster and knows more.
      queryClient.setQueryData<Job[]>(['jobs'], (old = []) => (old.some((j) => j.id === job.id) ? old : [job, ...old])),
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
