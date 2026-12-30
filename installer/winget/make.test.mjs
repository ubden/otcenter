// node --test installer/winget/make.test.mjs
import assert from 'node:assert/strict'
import { spawnSync } from 'node:child_process'
import crypto from 'node:crypto'
import fs from 'node:fs'
import os from 'node:os'
import path from 'node:path'
import { after, test } from 'node:test'
import { manifests, points, problems, versionOf, yaml } from './make.mjs'

const here = import.meta.dirname
const temp = fs.mkdtempSync(path.join(os.tmpdir(), 'otc-winget-'))
after(() => fs.rmSync(temp, { recursive: true, force: true }))

const version = versionOf(fs.readFileSync(path.join(here, '../../Cargo.toml'), 'utf8').replaceAll('\r', ''))
const texts = JSON.parse(fs.readFileSync(path.join(here, 'texts.json'), 'utf8'))
const some = { version: '1.2.3', sha256: 'AB'.repeat(32), date: '2027-01-31', texts, notes: { 'en-US': '- One\n- Two', 'tr-TR': '- Bir' } }

const run = (...args) => spawnSync(process.execPath, [path.join(here, 'make.mjs'), ...args], { encoding: 'utf8' })
const file = (name, content = 'MZ and more') => {
  const at = path.join(temp, name)
  fs.writeFileSync(at, content)
  return at
}

/** Reads the small part of YAML that make.mjs writes. */
function read(source) {
  const lines = source.split('\n').filter((l) => !l.startsWith('#'))
  let at = 0
  const depth = (l) => l.search(/[^ ]/)
  const value = (s, indent) => {
    if (s === '|-') {
      const block = []
      while (at < lines.length && (lines[at] === '' || depth(lines[at]) > indent)) block.push(lines[at++].slice(indent + 2))
      return block.join('\n').replace(/\n+$/, '')
    }
    if (s.startsWith("'")) return s.slice(1, -1).replaceAll("''", "'")
    return /^-?\d+$/.test(s) ? Number(s) : s === 'true' ? true : s === 'false' ? false : s
  }
  const map = (indent) => {
    const out = {}
    while (at < lines.length) {
      if (lines[at] === '') { at++; continue }
      if (depth(lines[at]) !== indent || lines[at][indent] === '-') break
      const [, key, rest] = lines[at++].slice(indent).match(/^(\w+):(?: (.*))?$/)
      out[key] = rest === undefined ? items(indent) : value(rest, indent)
    }
    return out
  }
  const items = (indent) => {
    const out = []
    while (at < lines.length && depth(lines[at]) === indent && lines[at][indent] === '-') {
      if (/^- \w+: /.test(lines[at].slice(indent))) {
        lines[at] = lines[at].replace('-', ' ')
        out.push(map(indent + 2))
      } else out.push(value(lines[at++].slice(indent + 2), indent))
    }
    return out
  }
  return map(0)
}

test('makes four manifests with the sum of the setup', () => {
  const setup = file(`OTCenter-${version}-setup.exe`)
  const done = run('--setup', setup, '--out', path.join(temp, 'out'), '--date', '2027-01-31')
  assert.equal(done.status, 0, done.stderr)
  const folder = path.join(temp, 'out/manifests/u/Ubden/OTCenter', version)
  assert.ok(done.stdout.includes(folder))
  assert.deepEqual(fs.readdirSync(folder).sort(), [
    'Ubden.OTCenter.installer.yaml',
    'Ubden.OTCenter.locale.en-US.yaml',
    'Ubden.OTCenter.locale.tr-TR.yaml',
    'Ubden.OTCenter.yaml',
  ])
  const installer = read(fs.readFileSync(path.join(folder, 'Ubden.OTCenter.installer.yaml'), 'utf8'))
  assert.deepEqual(installer.Installers, [
    {
      Architecture: 'x64',
      InstallerUrl: `https://github.com/ubden/otcenter/releases/download/v${version}/OTCenter-${version}-setup.exe`,
      InstallerSha256: crypto.createHash('sha256').update('MZ and more').digest('hex').toUpperCase(),
    },
  ])
  assert.equal(installer.PackageVersion, version)
  assert.equal(installer.ReleaseDate, '2027-01-31')
  assert.deepEqual(installer.ExpectedReturnCodes.map((c) => c.InstallerReturnCode), [1, 7, 10, 11])
})

test('refuses a setup that is missing, has another name or is no program', () => {
  const out = ['--out', path.join(temp, 'never')]
  assert.match(run('--setup', path.join(temp, 'no', `OTCenter-${version}-setup.exe`), ...out).stderr, /The setup is missing/)
  assert.match(run('--setup', file('OTCenter-9.9.9-setup.exe'), ...out).stderr, /must be called/)
  fs.mkdirSync(path.join(temp, 'text'))
  assert.match(run('--setup', file(`text/OTCenter-${version}-setup.exe`, 'text'), ...out).stderr, /not a Windows program/)
  assert.match(run('--setup', file(`OTCenter-${version}-setup.exe`), '--date', '2027-02-30', ...out).stderr, /Not a day/)
  assert.equal(run('--wrong').status, 1)
  assert.equal(fs.existsSync(path.join(temp, 'never')), false)
})

test('takes a trial setup only into a named folder, and says so in every file', () => {
  const setup = file(`OTCenter-${version}-trial-setup.exe`)
  const refused = run('--setup', setup)
  assert.equal(refused.status, 1)
  assert.match(refused.stderr, /trial setup/)
  assert.equal(run('--setup', setup, '--out', path.join(temp, 'trial')).status, 0)
  const folder = path.join(temp, 'trial/manifests/u/Ubden/OTCenter', version)
  for (const name of fs.readdirSync(folder)) assert.match(fs.readFileSync(path.join(folder, name), 'utf8'), /^# Made from a trial setup/)
})

test('every text comes back from the file as it was', () => {
  const hard = { A: "it's: # so", B: 'yes', C: '1.5', D: 'one\n\n  two: #\nthree', E: ['- x', 'ç ğ'], F: [{ G: 7, H: '{a}_b' }], I: true, J: ' x', K: '1E5' }
  assert.deepEqual(read(yaml(hard)), hard)
  for (const [language, name] of [['en-US', 'Ubden.OTCenter.locale.en-US.yaml'], ['tr-TR', 'Ubden.OTCenter.locale.tr-TR.yaml']]) {
    const m = read(manifests(some)[name])
    assert.equal(m.Description, texts[language].Description.join('\n\n'))
    assert.equal(m.InstallationNotes, texts[language].InstallationNotes)
    assert.deepEqual(m.Tags, texts[language].Tags)
    assert.equal(m.ReleaseNotes, some.notes[language])
  }
})

test('takes every point of the notes, with or without a dash', () => {
  assert.equal(points('\ufeff# OTCenter 1.2.3\r\n\r\n- One\r\nTwo\r\n  * Three - four\r\n## Five\r\n'), '- One\n- Two\n- Three - four')
  assert.equal(points('# Only a heading\n'), '')
})

test('stops at the limits of the schema', () => {
  const change = (language, c) => ({ ...some, texts: { ...texts, [language]: { ...texts[language], ...c } } })
  assert.throws(() => manifests(change('en-US', { ShortDescription: 'x'.repeat(257) })), /ShortDescription/)
  assert.throws(() => manifests(change('tr-TR', { Description: ['x'.repeat(10001)] })), /Description/)
  assert.throws(() => manifests(change('tr-TR', { Tags: Array.from({ length: 17 }, (_, i) => `t${i}`) })), /Tags/)
  assert.throws(() => manifests(change('tr-TR', { Tags: ['a', 'a'] })), /Tags/)
  assert.throws(() => manifests(change('en-US', { PrivacyUrl: 'www.ubden.com' })), /PrivacyUrl/)
  assert.throws(() => manifests({ ...some, sha256: 'ab'.repeat(32) }), /Installers/)
  assert.throws(() => manifests({ ...some, version: '1/2' }), /PackageVersion/)
  assert.throws(() => manifests({ ...some, notes: { ...some.notes, 'en-US': '' } }), /ReleaseNotes/)
  assert.deepEqual(problems({ ManifestType: 'version', Extra: 1 }).sort(), ['DefaultLocale', 'Extra', 'ManifestVersion', 'PackageIdentifier', 'PackageVersion'])
  assert.deepEqual(problems({ ManifestType: 'other' }), ['ManifestType'])
})

test('the texts say what is true today', () => {
  for (const t of Object.values(texts)) {
    const all = JSON.stringify(t)
    assert.doesNotMatch(all, /#1|!|\p{Extended_Pictographic}/u)
    assert.match(all, /own simulators|kendi simülatörleriyle/)
  }
  const made = read(manifests(some)['Ubden.OTCenter.installer.yaml'])
  const iss = fs.readFileSync(path.join(here, '../otcenter.iss'), 'utf8')
  assert.ok(iss.includes(made.ProductCode.slice(0, -'_is1'.length)))
  for (const own of ['NotRunning = 10;', 'EarlierIsBack = 11;']) assert.ok(iss.includes(own))
})
