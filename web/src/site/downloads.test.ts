import { expect, test } from 'vitest'
import windows from '../../../installer/build.ps1?raw'
import linux from '../../../installer/linux/build.sh?raw'
import mac from '../../../installer/mac/build.sh?raw'
import { ENDINGS, readRelease, systemOf } from './downloads'

const at = 'https://github.com/ubden/otcenter/releases/download/v0.1.0/'
const file = (name: string) => ({ name, size: 9_000_000, browser_download_url: at + name })

test('every file of a release finds its place, and only files of this repository', () => {
  const names = [
    'OTCenter-0.1.0-setup.exe',
    'OTCenter-0.1.0-portable.zip',
    'otcenter_0.1.0_amd64.deb',
    'otcenter_0.1.0_arm64.deb',
    'otcenter-0.1.0-1.x86_64.rpm',
    'otcenter-0.1.0-1.aarch64.rpm',
    'OTCenter-0.1.0-linux-x86_64.tar.gz',
    'OTCenter-0.1.0-linux-aarch64.tar.gz',
    'OTCenter-0.1.0-macos.pkg',
    'OTCenter-0.1.0-macos.tar.gz',
  ]
  const { version, files } = readRelease({
    tag_name: 'v0.1.0',
    assets: [
      ...names.map(file),
      file('SHA256SUMS.txt'),
      file('OTCenter-0.1.0.json'),
      { ...file('x-setup.exe'), browser_download_url: 'https://example.com/x-setup.exe' },
    ],
  })
  expect(version).toBe('0.1.0')
  const kinds = Object.values(ENDINGS).flat()
  expect(kinds.map(([kind]) => files[kind]?.url)).toEqual(names.map((n) => at + n))
  expect(readRelease({}).files).toEqual({})
})

test('the scripts still give these names', () => {
  expect(windows).toContain('$name-portable.zip')
  expect(windows).toContain('-setup')
  expect(linux).toContain('otcenter_$' + '{version}_$deb.deb')
  expect(linux).toContain('otcenter-$version-1.$arch.rpm')
  expect(linux).toContain('name=OTCenter-$version-linux-$arch')
  expect(mac).toContain('OTCenter-$version-macos.pkg')
  expect(mac).toContain('name=OTCenter-$version-macos')
})

test('the system of the visitor', () => {
  expect(systemOf('Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/140')).toBe('windows')
  expect(systemOf('Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Safari/605')).toBe('mac')
  expect(systemOf('Mozilla/5.0 (X11; Linux x86_64) Firefox/140')).toBe('linux')
  expect(systemOf('Mozilla/5.0 (Linux; Android 15) Chrome/140')).toBeUndefined()
  expect(systemOf('Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)')).toBeUndefined()
})
