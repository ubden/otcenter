/** Who makes OTCenter. Written here once; everything else takes it from here. */
export const MAKER = {
  name: 'Ubden®',
  site: 'https://www.ubden.com',
  /** The site as people write it. */
  shown: 'www.ubden.com',
  mail: 'support@ubden.com',
} as const

/** The web address of the source code. A build names its repository in full or as `owner/name`. */
export function sourceOf(repository: string | null | undefined) {
  const name = repository?.trim().replace(/\.git$/, '')
  if (!name) return undefined
  if (/^https:\/\/[^\s/]+\/\S+$/.test(name)) return name
  return /^[\w.-]+\/[\w.-]+$/.test(name) ? `https://github.com/${name}` : undefined
}

/** The page with every release, for a plant whose server cannot ask GitHub itself. */
export function releasesOf(repository: string | null | undefined) {
  const source = sourceOf(repository)?.replace(/\/+$/, '')
  return source?.startsWith('https://github.com/') ? `${source}/releases` : undefined
}

/** The day on which the program was made. It is the same day in every time zone. */
export function dayOf(built: string | null | undefined, locale: string): string | undefined {
  const day = new Date(`${built?.slice(0, 10)}T00:00`)
  return Number.isNaN(day.getTime()) ? undefined : day.toLocaleDateString(locale, { dateStyle: 'long' })
}
