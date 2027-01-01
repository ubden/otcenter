// Collects the licences of everything that is inside the programs: Rust packages with the C
// sources in them, the web packages, the fonts. Needs no network.
//
//   node installer/licences.mjs <file>     writes the text that goes with the programs
//   node installer/licences.mjs            only checks
//
// For another system the environment variable CARGO_BUILD_TARGET names it, such as
// x86_64-unknown-linux-musl. Two targets for one package stand with a comma between them.
//
// Ends with 1 when a package has a licence that nobody has agreed to yet.

import { execSync } from 'node:child_process'
import fs from 'node:fs'
import path from 'node:path'

const root = path.join(import.meta.dirname, '..')
const targets = (process.env.CARGO_BUILD_TARGET ?? 'x86_64-pc-windows-msvc').split(',')
/** The window and the helper for memory cards are only for Windows. */
const programsOf = (target) => [
  'otc-server',
  'otc-bridge',
  ...(target.includes('windows') ? ['otc-card', 'otc-desktop'] : []),
]

// All of them may be part of a program under the AGPL-3.0.
const agreed = new Set(
  'MIT MIT-0 Apache-2.0 BSD-2-Clause BSD-3-Clause ISC Zlib Unicode-3.0 CC0-1.0 Unlicense BSL-1.0 MPL-2.0 OFL-1.1 0BSD'.split(' '),
)

// C sources inside packages that link to a library. Cargo knows only the licence of the package
// around them. The texts are found in the folders like all others. Where a source file is named,
// the text stands only in its comment with these words.
const inside = {
  'libgit2-sys': [
    ['libgit2', 'GPL-2.0-only with the linking exception of its authors, which allows any program'],
    ['LibXDiff, Copyright (C) 2003 Davide Libenzi', 'LGPL-2.1-or-later'],
    ['llhttp', 'MIT'],
    ['PCRE2', 'BSD-3-Clause'],
    ['reftable', 'BSD-3-Clause'],
    ['sha1collisiondetection', 'MIT'],
    ['SHA-256 of RFC 6234', 'BSD-3-Clause'],
    ['histogram diff of JGit', 'BSD-3-Clause', 'libgit2/deps/xdiff/xhistogram.c', 'Google Inc.'],
    ['bsearch of BSD', 'BSD-3-Clause', 'libgit2/src/util/util.c', 'Regents of the University of California'],
    ['khash', 'MIT', 'libgit2/src/util/hashmap.h', 'Attractive Chaos'],
    ['utf8proc', 'MIT', 'libgit2/src/util/utf8.c', 'Public Software Group'],
    ['timsort', 'MIT', 'libgit2/src/util/tsort.c', 'Christopher Swenson'],
  ],
  'libz-sys': [['zlib', 'Zlib']],
  'libsqlite3-sys': [['SQLite', 'public domain']],
  ring: [['parts of BoringSSL', 'Apache-2.0 AND ISC']],
}

/** Reads expressions such as `(MIT OR Apache-2.0) AND ISC`; a slash is an old way to write OR. */
export function isAgreed(expression) {
  const words = expression.replaceAll('/', ' OR ').match(/[()]|[^\s()]+/g) ?? []
  let at = 0
  const one = () => {
    if (words[at] !== '(') {
      const ok = agreed.has(words[at++])
      // An exception only adds a permission to the licence before it.
      if (words[at] === 'WITH') at += 2
      return ok
    }
    at++
    const inner = any()
    at++
    return inner
  }
  const all = () => {
    let ok = one()
    while (words[at] === 'AND') {
      at++
      ok = one() && ok
    }
    return ok
  }
  const any = () => {
    let ok = all()
    while (words[at] === 'OR') {
      at++
      ok = all() || ok
    }
    return ok
  }
  const ok = any()
  return ok && at === words.length
}

const run = (command, folder = root) =>
  execSync(command, { cwd: folder, maxBuffer: 1 << 30, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'] })

function rustPackages(target) {
  const programs = programsOf(target)
  const about = JSON.parse(run(`cargo metadata --format-version 1 --locked --offline --filter-platform ${target}`))
  const packages = new Map(about.packages.map((p) => [p.id, p]))
  const nodes = new Map(about.resolve.nodes.map((n) => [n.id, n]))
  const own = new Set(about.workspace_members)
  const seen = new Set([...own].filter((id) => programs.includes(packages.get(id).name)))
  if (seen.size !== programs.length) throw new Error('a program is missing in the workspace')
  // Tools for the build and the tests are not inside the programs.
  for (const id of seen) {
    for (const d of nodes.get(id).deps) if (d.dep_kinds.some((k) => k.kind === null)) seen.add(d.pkg)
  }
  return [...seen]
    .filter((id) => !own.has(id))
    .map((id) => packages.get(id))
    .map((p) => ({
      name: p.name,
      version: p.version,
      licence: p.license ?? '',
      source: p.repository ?? p.homepage ?? `https://crates.io/crates/${p.name}`,
      authors: p.authors.map((a) => a.replace(/\s*<.*>/, '')),
      folder: path.dirname(p.manifest_path),
      links: !!p.links,
    }))
}

function webPackages() {
  const listed = Object.values(JSON.parse(run('pnpm licenses list --prod --json', path.join(root, 'web')))).flat()
  const found = listed
    .filter((p) => !p.name.startsWith('@types/'))
    .flatMap((p) => p.paths.map((folder, i) => ({ ...p, folder: path.resolve(folder), version: p.versions[i] })))
  // The style sheet and the way pieces are loaded come from tools of the build.
  for (const name of ['tailwindcss', 'vite']) {
    const folder = fs.realpathSync(path.join(root, 'web/node_modules', name))
    const p = JSON.parse(fs.readFileSync(path.join(folder, 'package.json'), 'utf8'))
    found.push({ ...p, folder })
  }
  return found.map((p) => ({
    name: p.name,
    version: p.version,
    licence: p.license,
    source: p.homepage ?? `https://www.npmjs.com/package/${p.name}`,
    authors: [p.author?.name ?? p.author].filter(Boolean),
    folder: p.folder,
  }))
}

const isLicence = /^(licen[cs]e|copying|notice|unlicense|copyright|ofl)([-_.].*)?$/i
// Parts that the programs do not contain, and folders with code of the tests.
const leftOut = /^(tests?|benches|benchmarks|examples|fuzz|target|contrib|zlib-ng|winhttp|node_modules)$/i

function licenceFiles(folder, depth = 0) {
  return fs.readdirSync(folder, { withFileTypes: true }).flatMap((e) => {
    const file = path.join(folder, e.name)
    if (e.isDirectory()) return depth < 4 && !leftOut.test(e.name) ? licenceFiles(file, depth + 1) : []
    return isLicence.test(e.name) && !/\.(rs|c|h|js|html)$/i.test(e.name) ? [file] : []
  })
}

const clean = (text) =>
  text
    .replace(/^\uFEFF/, '')
    .replaceAll('\r\n', '\n')
    .replace(/[ \t]+$/gm, '')
    .replace(/^\n+|\n+$/g, '')

const mitText = `Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.`

const mit = (who) => `MIT License\n\nCopyright (c) ${who}\n\n${mitText}`

/** The comment of a C source file that has these words, without its stars. */
export function notice(source, words) {
  const found = (clean(source).match(/\/\*[^]*?\*\//g) ?? []).filter((c) => c.includes(words))
  if (found.length !== 1) return
  const text = clean(found[0].replace(/^\/\*+|\*+\/$/g, '').replace(/^ ?\*(?: |$)/gm, ''))
  // The one of timsort only names the licence.
  if (/\b(permission is hereby granted|redistribution and use)\b/i.test(text)) return text
  return /\bMIT license\b/i.test(text) ? `${text}\n\n${mitText}` : undefined
}

// Part of webview2-com-sys, which brings the library of Microsoft without its licence.
const webview = `Copyright (C) Microsoft Corporation. All rights reserved.

Redistribution and use in source and binary forms, with or without
modification, are permitted provided that the following conditions are
met:

   * Redistributions of source code must retain the above copyright
notice, this list of conditions and the following disclaimer.
   * Redistributions in binary form must reproduce the above
copyright notice, this list of conditions and the following disclaimer
in the documentation and/or other materials provided with the
distribution.
   * The name of Microsoft Corporation, or the names of its contributors
may not be used to endorse or promote products derived from this
software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
"AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.`

function collect(packages) {
  /** Text without spaces and capitals -> the text and everybody who uses it */
  const texts = new Map()
  const add = (text, user) => {
    const key = text.toLowerCase().replace(/\s+/g, ' ')
    const known = texts.get(key) ?? { text, users: new Set() }
    known.users.add(user)
    texts.set(key, known)
  }
  const bare = []
  for (const p of packages) {
    const files = licenceFiles(p.folder)
    for (const f of files) {
      const inner = path.relative(p.folder, path.dirname(f)).replaceAll('\\', '/')
      add(clean(fs.readFileSync(f, 'utf8')), `${p.name} ${p.version}${inner && ` (${inner})`}`)
    }
    if (!files.some((f) => path.dirname(f) === p.folder)) bare.push(p)
    for (const [piece, , file, words] of inside[p.name] ?? []) {
      if (!file) continue
      const at = path.join(p.folder, file)
      const text = fs.existsSync(at) && notice(fs.readFileSync(at, 'utf8'), words)
      if (!text) throw new Error(`${p.name} ${p.version}: the notice of ${piece} is no longer in ${file}`)
      add(text, `${p.name} ${p.version} (${piece}, ${file})`)
    }
  }
  const apache = [...texts.values()].find((t) => /^\s*Apache License\s+Version 2\.0, January 2004/.test(t.text))
  for (const p of bare) {
    const user = `${p.name} ${p.version} (standard text, the package brings none)`
    if (/\bMIT\b/.test(p.licence)) add(mit(p.authors.join(', ') || `the authors of ${p.name}`), user)
    else if (/\bApache-2\.0\b/.test(p.licence) && apache) apache.users.add(user)
    else throw new Error(`no licence text for ${p.name} ${p.licence}`)
  }
  if (packages.some((p) => p.name === 'webview2-com-sys')) add(webview, 'WebView2Loader (in webview2-com-sys)')
  return [...texts.values()].sort((a, b) => b.users.size - a.users.size)
}

function write(file, rust, web) {
  const line = '='.repeat(80)
  const parted = (p) => (inside[p.name] ?? []).map(([name, licence]) => `\n    contains ${name}: ${licence}`).join('')
  const row = (p) => `${p.name} ${p.version}\n    ${p.licence}\n    ${p.source}${parted(p)}`
  const texts = collect([...rust, ...web])
  const parts = [
    'OTCenter başka kişilerin açık kaynak yazılımlarını içerir. Aşağıda adları, lisansları ve\nkaynak kodlarının adresleri var; ardından lisans metinleri gelir.',
    'OTCenter contains open source software of other people. Their names, licences and the places\nof their source code are listed below, followed by the texts of the licences.',
    'The standard library of Rust is part of every program. Its licences are in RUST-LIBRARY-LICENSES.html.',
    `${line}\nRust (${rust.length})\n${line}`,
    rust.map(row).join('\n'),
    `${line}\nWeb (${web.length})\n${line}`,
    web.map(row).join('\n'),
    ...texts.map((t) => `${line}\n${[...t.users].join('\n')}\n${line}\n\n${t.text}`),
  ]
  fs.writeFileSync(file, `${parts.join('\n\n')}\n`)
  console.log(`${file}: ${rust.length + web.length} packages, ${texts.length} texts`)
}

if (process.argv[1] === import.meta.filename) {
  const byName = (a, b) => a.name.localeCompare(b.name, 'en') || a.version.localeCompare(b.version, 'en')
  const all = new Map(targets.flatMap(rustPackages).map((p) => [`${p.name} ${p.version}`, p]))
  const [rust, web] = [[...all.values()].sort(byName), webPackages().sort(byName)]
  const strange = [...rust, ...web].filter((p) => !isAgreed(p.licence))
  for (const p of strange) console.error(`${p.name} ${p.version}: "${p.licence}"`)
  const unknown = rust.filter((p) => p.links && !inside[p.name])
  for (const p of unknown) console.error(`${p.name} ${p.version}: which C sources are in it?`)
  if (strange.length || unknown.length) process.exit(1)
  if (process.argv[2]) write(process.argv[2], rust, web)
  else console.log(`${rust.length + web.length} packages, all licences agreed`)
}
