// Makes the winget manifests of a release from its setup file. Needs no network and no packages.
//
//   node installer/winget/make.mjs [--setup <file>] [--date YYYY-MM-DD] [--out <folder>]
//
//   --setup   default: installer/out/OTCenter-<version>-setup.exe
//   --date    day of the release, default: today
//   --out     default: installer/out/winget
//
// The version comes from Cargo.toml, the texts from texts.json, the notes from docs/surumler.
// Everything is checked against the limits of the schema before a file is written. A trial setup
// is taken only when both --setup and --out are given; its manifests are not for sending.
// What to do with the result: docs/magaza.md.

import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { parseArgs } from 'node:util'

const root = path.join(import.meta.dirname, '../..')
const SCHEMA = '1.28.0'
const REPOSITORY = 'https://github.com/ubden/otcenter'
const ID = 'Ubden.OTCenter'
/** AppId of otcenter.iss, with the ending that Inno Setup gives it in the list of programs. */
const PRODUCT = '{1AB6D3F8-1761-4928-ACF1-D6C551B6CAD0}_is1'
/** winget knows 2, 5 and 8 of Inno Setup itself. 10 and 11 are our own, see otcenter.iss. */
const CODES = [1, 7, 10, 11]

/** Something that a person can put right. */
export class Wrong extends Error {
  constructor(turkish, english) {
    super(`${turkish}\n${english}`)
  }
}

function say(turkish, english) {
  console.log(`${turkish}\n  ${english}`)
}

// The limits of https://aka.ms/winget-manifest.<kind>.1.28.0.schema.json for the fields used here.

const length = (n, min, max) => n >= min && n <= max
const text = (min, max, shape = /^/) => (v) => typeof v === 'string' && length([...v].length, min, max) && shape.test(v) && !/[^\P{C}\n]/u.test(v)
const line = (min, max, shape) => (v) => text(min, max, shape)(v) && !v.includes('\n')
const oneOf = (...known) => (v) => known.includes(v)
const list = (max, each) => (v) => Array.isArray(v) && length(v.length, 1, max) && v.every(each) && new Set(v.map((x) => JSON.stringify(x))).size === v.length
const group = (need, may) => (v) => faults(v, need, may).length === 0
const yes = (v) => typeof v === 'boolean'
const url = line(1, 2048, /^https?:\/\/.+$/i)
const day = (v) => /^\d{4}-\d\d-\d\d$/.test(v) && new Date(`${v}T00:00:00Z`).toJSON()?.slice(0, 10) === v
const code = (v) => Number.isInteger(v) && v !== 0 && Math.abs(v) < 2 ** 31

const always = (kind) => ({
  PackageIdentifier: line(3, 128, /^[^.\s\\/:*?"<>|]{1,32}(\.[^.\s\\/:*?"<>|]{1,32}){1,7}$/),
  PackageVersion: line(1, 128, /^[^\\/:*?"<>|]+$/),
  ManifestType: oneOf(kind),
  ManifestVersion: oneOf(SCHEMA),
})
const locale = line(2, 20, /^([a-z]{2,3}|i-[a-z]+|x-[a-z]{1,8})(-[a-z]{1,8})*$/i)
const words = {
  PublisherUrl: url,
  PublisherSupportUrl: url,
  PrivacyUrl: url,
  PackageUrl: url,
  LicenseUrl: url,
  Copyright: line(3, 512),
  Description: text(3, 10000),
  Tags: list(16, line(1, 40)),
  ReleaseNotes: text(1, 10000),
  ReleaseNotesUrl: url,
  InstallationNotes: text(1, 10000),
  Documentations: list(256, group({ DocumentLabel: line(1, 100), DocumentUrl: url })),
}
const named = {
  Publisher: line(2, 256),
  PackageName: line(2, 256),
  License: line(3, 512),
  ShortDescription: line(3, 256),
}
/** What a manifest must have, and what it may have. */
const KINDS = {
  version: [{ ...always('version'), DefaultLocale: locale }],
  installer: [
    {
      ...always('installer'),
      InstallerType: oneOf('inno'),
      Installers: list(1024, group({ Architecture: oneOf('x64'), InstallerUrl: url, InstallerSha256: line(64, 64, /^[A-F0-9]+$/) })),
    },
    {
      Platform: list(2, oneOf('Windows.Desktop', 'Windows.Universal')),
      MinimumOSVersion: line(1, 23, /^\d{1,5}(\.\d{1,5}){0,3}$/),
      Scope: oneOf('user', 'machine'),
      InstallModes: list(3, oneOf('interactive', 'silent', 'silentWithProgress')),
      UpgradeBehavior: oneOf('install', 'uninstallPrevious', 'deny'),
      ElevationRequirement: oneOf('elevationRequired', 'elevationProhibited', 'elevatesSelf'),
      ProductCode: line(1, 255),
      ReleaseDate: day,
      RequireExplicitUpgrade: yes,
      UnsupportedArguments: list(2, oneOf('log', 'location')),
      ExpectedReturnCodes: list(128, group({ InstallerReturnCode: code, ReturnResponse: oneOf('custom') }, { ReturnResponseUrl: url })),
    },
  ],
  defaultLocale: [{ ...always('defaultLocale'), ...named, PackageLocale: locale }, { ...words, Moniker: line(1, 40) }],
  locale: [{ ...always('locale'), PackageLocale: locale }, { ...named, ...words }],
}

function faults(v, need, may = {}) {
  const known = { ...need, ...may }
  return [
    ...Object.keys(need).filter((k) => v?.[k] === undefined),
    ...Object.entries(v ?? {}).flatMap(([k, x]) => (known[k]?.(x) ? [] : [k])),
  ]
}

/** The fields that the schema would refuse. */
export function problems(manifest) {
  const kind = KINDS[manifest.ManifestType]
  return kind ? faults(manifest, ...kind) : ['ManifestType']
}

function scalar(v, indent) {
  if (typeof v !== 'string') return String(v)
  if (v.includes('\n')) return `|-\n${v.replace(/^(?=.)/gm, indent)}`
  const plain = /^[\p{L}\d][\p{L}\d ._/()+,®-]*$/u.test(v) || /^https?:\/\/[^\s#]+$/.test(v)
  // A reader would take these for something else than a text.
  const other = /^([\d.]+(e\d+)?|0x.*|true|false|yes|no|on|off|null|y|n)$/i.test(v) && !/^\d+\.\d+\.\d/.test(v)
  return plain && !other && v === v.trim() ? v : `'${v.replaceAll("'", "''")}'`
}

export function yaml(manifest) {
  const pair = ([k, v], indent) => {
    if (!Array.isArray(v)) return `${indent}${k}: ${scalar(v, `${indent}  `)}`
    const items = v.map((x) => {
      if (typeof x !== 'object') return `${indent}- ${scalar(x, `${indent}  `)}`
      const lines = Object.entries(x).map((e) => pair(e, `${indent}  `)).join('\n')
      return `${indent}- ${lines.slice(indent.length + 2)}`
    })
    return `${indent}${k}:\n${items.join('\n')}`
  }
  return Object.entries(manifest).map((e) => pair(e, '')).join('\n')
}

/** The four manifests, by the name of their file. */
export function manifests({ version, sha256, date, texts, notes, trial = false }) {
  const head = { PackageIdentifier: ID, PackageVersion: version }
  const tail = (type) => ({ ManifestType: type, ManifestVersion: SCHEMA })
  const speak = (language) => {
    const t = texts[language]
    return {
      ...head,
      PackageLocale: language,
      Publisher: 'Ubden®',
      PublisherUrl: 'https://www.ubden.com',
      PublisherSupportUrl: `${REPOSITORY}/issues`,
      PrivacyUrl: t.PrivacyUrl,
      PackageName: 'OTCenter',
      PackageUrl: REPOSITORY,
      License: 'AGPL-3.0-or-later',
      LicenseUrl: `${REPOSITORY}/blob/v${version}/LICENSE`,
      Copyright: `© ${date.slice(0, 4)} Ubden®`,
      ShortDescription: t.ShortDescription,
      Description: t.Description.join('\n\n'),
      ...(language === 'en-US' && { Moniker: 'otcenter' }),
      Tags: t.Tags,
      ReleaseNotes: notes[language],
      ReleaseNotesUrl: `${REPOSITORY}/releases/tag/v${version}`,
      InstallationNotes: t.InstallationNotes,
      Documentations: t.Documentations,
      ...tail(language === 'en-US' ? 'defaultLocale' : 'locale'),
    }
  }
  const all = {
    [`${ID}.yaml`]: { ...head, DefaultLocale: 'en-US', ...tail('version') },
    [`${ID}.installer.yaml`]: {
      ...head,
      Platform: ['Windows.Desktop'],
      MinimumOSVersion: '10.0.14393.0',
      InstallerType: 'inno',
      Scope: 'machine',
      InstallModes: ['interactive', 'silent', 'silentWithProgress'],
      ExpectedReturnCodes: CODES.map((c) => ({
        InstallerReturnCode: c,
        ReturnResponse: 'custom',
        ReturnResponseUrl: `${REPOSITORY}/blob/main/docs/kurulum-kodlari.md`,
      })),
      UpgradeBehavior: 'install',
      ProductCode: PRODUCT,
      ReleaseDate: date,
      // OTCenter updates itself, and a plant decides when: "winget upgrade --all" passes it by.
      RequireExplicitUpgrade: true,
      UnsupportedArguments: ['location'],
      ElevationRequirement: 'elevationRequired',
      Installers: [
        {
          Architecture: 'x64',
          InstallerUrl: `${REPOSITORY}/releases/download/v${version}/OTCenter-${version}-setup.exe`,
          InstallerSha256: sha256,
        },
      ],
      ...tail('installer'),
    },
    [`${ID}.locale.en-US.yaml`]: speak('en-US'),
    [`${ID}.locale.tr-TR.yaml`]: speak('tr-TR'),
  }
  return Object.fromEntries(
    Object.entries(all).map(([name, m]) => {
      const bad = problems(m)
      if (bad.length) {
        throw new Wrong(
          `${name}: şu alanlar winget kurallarına uymuyor: ${bad.join(', ')}. Metinler installer/winget/texts.json ve docs/surumler içindedir.`,
          `${name}: these fields break the rules of winget: ${bad.join(', ')}. The texts are in installer/winget/texts.json and docs/surumler.`,
        )
      }
      const schema = `# yaml-language-server: $schema=https://aka.ms/winget-manifest.${m.ManifestType}.${SCHEMA}.schema.json`
      const warning = trial ? '# Made from a trial setup. Do not send it.\n' : ''
      return [name, `${warning}${schema}\n\n${yaml(m)}\n`]
    }),
  )
}

export function versionOf(toml) {
  const found = toml.split(/^\[workspace\.package\]$/m)[1]?.match(/^version = "(\d+\.\d+\.\d+)"$/m)?.[1]
  if (!found) throw new Wrong('Cargo.toml içinde sürüm bulunamadı.', 'No version found in Cargo.toml.')
  return found
}

/** One point in each line, read like in release-key.mjs: a heading is left out, a missing dash is no error. */
export function points(text) {
  const lines = text.replace(/^\ufeff/, '').split(/\r?\n/).map((l) => l.trim())
  return lines.filter((l) => l && !l.startsWith('#')).map((l) => `- ${l.replace(/^[-*]\s+/, '')}`).join('\n')
}

function notesOf(version, language) {
  const file = path.join(root, 'docs/surumler', `${version}.${language}.md`)
  if (!fs.existsSync(file)) {
    throw new Wrong(`Sürüm notu yok: docs/surumler/${version}.${language}.md`, `The notes of the release are missing: docs/surumler/${version}.${language}.md`)
  }
  return points(fs.readFileSync(file, 'utf8'))
}

function main() {
  const { values } = parseArgs({ options: { setup: { type: 'string' }, date: { type: 'string' }, out: { type: 'string' } } })
  const version = versionOf(fs.readFileSync(path.join(root, 'Cargo.toml'), 'utf8').replaceAll('\r', ''))
  const name = `OTCenter-${version}-setup.exe`
  const setup = path.resolve(values.setup ?? path.join(root, 'installer/out', name))
  const trial = path.basename(setup) === `OTCenter-${version}-trial-setup.exe`

  if (trial ? !values.out : path.basename(setup) !== name) {
    throw new Wrong(
      trial
        ? 'Bu bir deneme kurulumu; winget’e gönderilmez. Yalnızca denemek için --out ile başka bir klasör verin.'
        : `Kurulum dosyasının adı ${name} olmalı, verilen: ${path.basename(setup)}`,
      trial
        ? 'This is a trial setup and not for winget. Only to try the script, name another folder with --out.'
        : `The setup must be called ${name}, given: ${path.basename(setup)}`,
    )
  }
  if (!fs.existsSync(setup)) {
    throw new Wrong(
      `Kurulum dosyası yok: ${setup}\nÖnce sürümü yapın: installer\\build.ps1 -Key <anahtar> (docs/guncelleme.md).`,
      `The setup is missing: ${setup}\nMake the release first: installer\\build.ps1 -Key <key> (docs/guncelleme.md).`,
    )
  }
  const date = values.date ?? new Date().toLocaleDateString('sv-SE')
  if (!day(date)) throw new Wrong(`Geçerli bir gün değil: ${date}. Biçim: 2027-01-31`, `Not a day: ${date}. It is written like 2027-01-31.`)
  const bytes = fs.readFileSync(setup)
  if (bytes.toString('latin1', 0, 2) !== 'MZ') throw new Wrong(`Bu bir Windows programı değil: ${setup}`, `This is not a Windows program: ${setup}`)

  const made = manifests({
    version,
    sha256: crypto.hash('sha256', bytes).toUpperCase(),
    date,
    trial,
    texts: JSON.parse(fs.readFileSync(path.join(import.meta.dirname, 'texts.json'), 'utf8')),
    notes: { 'en-US': notesOf(version, 'en'), 'tr-TR': notesOf(version, 'tr') },
  })
  const folder = path.join(path.resolve(values.out ?? path.join(root, 'installer/out/winget')), 'manifests/u/Ubden/OTCenter', version)
  fs.mkdirSync(folder, { recursive: true })
  for (const [file, content] of Object.entries(made)) fs.writeFileSync(path.join(folder, file), content)

  say(`winget bildirimleri hazır: ${folder}`, `The winget manifests are ready: ${folder}`)
  if (trial) say('Deneme kurulumundan yapıldılar, göndermeyin.', 'They were made from a trial setup, do not send them.')
  else say(`Denetlemek için: winget validate --manifest "${folder}"`, `To check them: winget validate --manifest "${folder}"`)
}

if (process.argv[1] && path.resolve(process.argv[1]) === import.meta.filename) {
  try {
    main()
  } catch (e) {
    if (!(e instanceof Wrong) && !e.code?.startsWith?.('ERR_PARSE_ARGS')) throw e
    console.error(e.message)
    process.exitCode = 1
  }
}
