import { QueryClient, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useMemo } from 'react'
import { ApiError, api } from './client'
import type {
  AppState,
  Area,
  AuditCheck,
  AuditEntry,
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
  Family,
  Job,
  LibraryData,
  Model,
  NetworkState,
  Placement,
  Role,
  Sample,
  ScreenPolicy,
  TextView,
  User,
  Vendor,
  Version,
  VersionDetail,
  Watch,
} from './types'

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
export const useUsers = () => useQuery({ queryKey: ['users'], queryFn: load<User[]>('/users') })
export const useDemo = () => useQuery({ queryKey: ['demo'], queryFn: load<DemoDevice[]>('/demo') })
export const useAuditCheck = () =>
  useQuery({ queryKey: ['audit', 'verify'], queryFn: load<AuditCheck>('/audit/verify'), staleTime: 0 })
export const useAudit = () =>
  useQuery({ queryKey: ['audit'], queryFn: load<AuditEntry[]>('/audit?limit=300'), staleTime: 0 })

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

export const useStatuses = () => {
  const q = useQuery({ queryKey: ['status'], queryFn: load<DeviceStatus[]>('/status') })
  return useMemo(() => new Map((q.data ?? []).map((s) => [s.device_id, s])), [q.data])
}

export const useBackups = () => {
  const q = useQuery({ queryKey: ['backups'], queryFn: load<BackupState[]>('/backups') })
  return useMemo(() => new Map((q.data ?? []).map((b) => [b.device_id, b])), [q.data])
}
export const useBackupPolicy = () =>
  useQuery({ queryKey: ['backup-policy'], queryFn: load<BackupPolicy>('/backups/policy') })
export const useJobs = () => useQuery({ queryKey: ['jobs'], queryFn: load<Job[]>('/jobs') })
export const useWatches = () => useQuery({ queryKey: ['watches'], queryFn: load<Watch[]>('/watches') })
export const useBridges = () => useQuery({ queryKey: ['bridges'], queryFn: load<Bridge[]>('/bridges') })
export const useNetwork = () => useQuery({ queryKey: ['network'], queryFn: load<NetworkState>('/network') })
export const useScreen = (device: string) =>
  useQuery({ queryKey: ['screen', device], queryFn: load<DeviceScreen>(`/devices/${device}/screen`) })
export const useScreenPolicy = () =>
  useQuery({ queryKey: ['screen-policy'], queryFn: load<ScreenPolicy>('/screens/policy') })
export const useVersions = (device: string) =>
  useQuery({ queryKey: ['versions', device], queryFn: load<Version[]>(`/devices/${device}/versions`) })
export const useVersion = (id: string) =>
  useQuery({ queryKey: ['version', id], queryFn: load<VersionDetail>(`/versions/${id}`) })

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

export interface Entry {
  vendor: Vendor
  family: Family
  model: Model
}

/** Brand and model, except for the stand-ins, which have no brand. */
export const fullName = (e: Entry) => (e.vendor.id === 'generic' ? e.model.name : `${e.vendor.name} ${e.model.name}`)

/** The family when it says more than the model name already does. */
export const familyName = (e: Entry) =>
  e.vendor.id === 'generic' || e.model.name.includes(e.family.name) ? '' : e.family.name

/** The library with an index by model id. */
export function useLibrary() {
  const q = useQuery({ queryKey: ['library'], queryFn: load<LibraryData>('/library'), staleTime: Infinity })
  return useMemo(() => {
    const vendors = q.data?.vendors ?? []
    const entries: Entry[] = vendors.flatMap((v) =>
      v.families.flatMap((family) => family.models.map((model) => ({ vendor: v.vendor, family, model }))),
    )
    return { ready: !!q.data, vendors, entries, byId: new Map(entries.map((e) => [e.model.id, e])) }
  }, [q.data])
}

/** A change on the server that refreshes the named queries afterwards. */
export function useChange<In, Out = void>(run: (input: In) => Promise<Out>, ...refresh: string[]) {
  const client = useQueryClient()
  return useMutation({
    mutationFn: run,
    onSuccess: () => Promise.all(refresh.map((key) => client.invalidateQueries({ queryKey: [key] }))),
  })
}

const RANK: Role[] = ['viewer', 'operator', 'engineer', 'admin']

/** Whether the signed-in user has at least this role. The server checks again. */
export function useCan(role: Role) {
  const mine = useAppState().data?.user?.role
  return !!mine && RANK.indexOf(mine) >= RANK.indexOf(role)
}
