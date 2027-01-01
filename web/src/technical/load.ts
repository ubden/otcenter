import { useQuery } from '@tanstack/react-query'
import type { StandardFile, TechnicalFile } from './types.ts'

const files = import.meta.glob<TechnicalFile | StandardFile>('../../../technical/*.json', { import: 'default' })

/** The files of a maker: `siemens.json`, or `siemens-hmi.json` and `siemens-classic.json`. */
export const filesOf = (vendor: string, paths: string[]) =>
  paths.filter((path) => {
    const name = path.slice(path.lastIndexOf('/') + 1, -'.json'.length)
    return name === vendor || name.startsWith(`${vendor}-`)
  })

const EMPTY: StandardFile = { sources: {}, kinds: {}, pinouts: {} }

/** What the library knows of the sockets, values and faults of a maker's devices; loaded when somebody looks closely. */
export const useTechnical = (vendor: string) =>
  useQuery({
    queryKey: ['technical', vendor],
    queryFn: async () => {
      const standard = Object.keys(files).find((path) => path.endsWith('/standard.json'))
      const [usual, ...own] = await Promise.all([
        standard ? (files[standard]!() as Promise<StandardFile>) : EMPTY,
        ...filesOf(vendor, Object.keys(files)).map((path) => files[path]!() as Promise<TechnicalFile>),
      ])
      return { standard: usual, files: own.filter((f) => f.vendor === vendor) }
    },
    staleTime: Infinity,
    // The library page of the project has no server, but it has these files.
    enabled: true,
  })
