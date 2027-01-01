import { SOURCE } from './ui'

export type System = 'windows' | 'linux' | 'mac'
export type FileKind = 'setup' | 'portable' | 'deb' | 'debArm' | 'rpm' | 'rpmArm' | 'tar' | 'tarArm' | 'pkg' | 'macTar'

/** How the files of a release end. The scripts below `installer/` give them their names. */
export const ENDINGS: Record<System, [FileKind, string][]> = {
  windows: [
    ['setup', '-setup.exe'],
    ['portable', '-portable.zip'],
  ],
  linux: [
    ['deb', '_amd64.deb'],
    ['debArm', '_arm64.deb'],
    ['rpm', '.x86_64.rpm'],
    ['rpmArm', '.aarch64.rpm'],
    ['tar', '-linux-x86_64.tar.gz'],
    ['tarArm', '-linux-aarch64.tar.gz'],
  ],
  mac: [
    ['pkg', '-macos.pkg'],
    ['macTar', '-macos.tar.gz'],
  ],
}

export interface Release {
  version: string
  files: Partial<Record<FileKind, { url: string; size: number }>>
}

interface Answer {
  prerelease?: unknown
  tag_name?: unknown
  assets?: { name?: unknown; size?: unknown; browser_download_url?: unknown }[]
}

/** What GitHub says about a release, without anything that is no file of ours. */
export function readRelease({ tag_name, assets }: Answer): Release {
  const files: Release['files'] = {}
  for (const { name, size, browser_download_url: url } of Array.isArray(assets) ? assets : []) {
    if (typeof url !== 'string' || !url.startsWith(`${SOURCE}/releases/download/`)) continue
    const kind = Object.values(ENDINGS)
      .flat()
      .find(([, ending]) => String(name).endsWith(ending))?.[0]
    if (kind) files[kind] = { url, size: Number(size) || 0 }
  }
  return { version: String(tag_name ?? '').replace(/^v/, ''), files }
}

async function ask(): Promise<Release | null> {
  // The address for the latest one answers with an error as long as there is none.
  const answer = await fetch('https://api.github.com/repos/ubden/otcenter/releases?per_page=10')
  if (!answer.ok) throw new Error(String(answer.status))
  const latest = ((await answer.json()) as Answer[]).find((r) => !r.prerelease)
  return latest ? readRelease(latest) : null
}

let asked: Promise<Release | null> | undefined

/** The latest published release, or `null` while there is none. GitHub is asked once, and again only after a failure. */
export function latestRelease(): Promise<Release | null> {
  asked ??= ask().catch((e) => {
    asked = undefined
    throw e
  })
  return asked
}

/** The system of the visitor, as far as the browser says. */
export function systemOf(browser: string): System | undefined {
  if (/Android|iPhone|iPad/.test(browser)) return
  if (browser.includes('Windows')) return 'windows'
  if (browser.includes('Mac OS X')) return 'mac'
  if (browser.includes('Linux')) return 'linux'
}
