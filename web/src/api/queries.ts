import { QueryClient, useMutation, useQuery, useQueryClient } from '@tanstack/react-query'
import { useMemo } from 'react'
import { ApiError, api } from './client'
import type {
  AppState,
  Area,
  AuditCheck,
  AuditEntry,
  DemoDevice,
  Device,
  DeviceStatus,
  DriverInfo,
  Event,
  Family,
  LibraryData,
  Model,
  Placement,
  Role,
  Sample,
  User,
  Vendor,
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
