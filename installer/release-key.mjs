// Makes the key that signs releases, and signs them. Needs no network and no packages.
//
//   node installer/release-key.mjs new <file>
//       A new key. The private half goes to this file, encrypted, and never into the repository.
//       The public half goes to release-keys.txt and with that into the programs.
//   node installer/release-key.mjs check <file> <version>
//       Whether the key and the notes are ready for this release.
//   node installer/release-key.mjs sign <file> <setup>
//       Writes OTCenter-<version>.json and .json.sig beside the setup.
//
//   --keys <file>     another list than release-keys.txt, for a trial
//   --notes <folder>  another folder than docs/surumler, for a trial
//
// The passphrase is asked for on the terminal. Without one it comes from the environment
// variable OTCENTER_KEY_PASSPHRASE. It is never an argument: others could see that in the list
// of processes. The rules for a release are in crates/otc-update and docs/guncelleme.md.

import crypto from 'node:crypto'
import fs from 'node:fs'
import path from 'node:path'
import { parseArgs } from 'node:util'

const root = path.join(import.meta.dirname, '..')
const VERSION = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/
const LONGEST = 64 * 1024
const LARGEST = 500 * 1024 * 1024
/** Whoever finds the file can try passphrases as fast as his computer allows. */
const SHORTEST = 16

/** Something that a person can put right. */
class Wrong extends Error {
  constructor(turkish, english) {
    super(`${turkish}\n${english}`)
  }
}

function say(turkish, english) {
  console.log(`${turkish}\n  ${english}`)
}

/** One line from the terminal that nobody sees. */
function hidden(question) {
  const { stdin, stdout } = process
  if (!stdin.isTTY) {
    throw new Wrong(
      'Parola sorulamıyor: bu bir komut penceresi değil. OTCENTER_KEY_PASSPHRASE ortam değişkenini kullanın.',
      'Cannot ask for the passphrase without a terminal. Use the environment variable OTCENTER_KEY_PASSPHRASE.',
    )
  }
  return new Promise((done, failed) => {
    let text = ''
    const end = () => {
      stdin.off('data', hear)
      stdin.setRawMode(false)
      stdin.pause()
      stdout.write('\n')
    }
    const hear = (piece) => {
      // Arrows and the like
      if (piece.startsWith('\u001b')) return
      for (const c of piece) {
        if (c === '\r' || c === '\n') {
          end()
          return done(text)
        }
        if (c === '\u0003') {
          end()
          return failed(new Wrong('Vazgeçildi.', 'Given up.'))
        }
        if (c === '\b' || c === '\u007f') text = [...text].slice(0, -1).join('')
        else if (c >= ' ') text += c
      }
    }
    stdout.write(question)
    stdin.setEncoding('utf8')
    stdin.setRawMode(true)
    stdin.on('data', hear)
    stdin.resume()
  })
}

function given() {
  return process.env.OTCENTER_KEY_PASSPHRASE || undefined
}

async function newPassphrase() {
  let first = given()
  if (!first) {
    say(
      `Anahtar dosyası için bir parola belirleyin, en az ${SHORTEST} karakter. Birbiriyle ilgisiz dört beş kelime iyidir. Yazarken görünmez.`,
      `Choose a passphrase for the file, at least ${SHORTEST} characters. Four or five words that do not belong together are good. It is not shown.`,
    )
    first = await hidden('Parola / Passphrase: ')
    if ((await hidden('Bir daha / Once more: ')) !== first) {
      throw new Wrong('İki parola aynı değil.', 'These are two different passphrases.')
    }
  }
  if ([...first].length < SHORTEST) {
    throw new Wrong(`Parola en az ${SHORTEST} karakter olmalı.`, `The passphrase needs at least ${SHORTEST} characters.`)
  }
  return first
}

/** The real place, also when the file is not there yet and a folder above is a link. */
function real(file) {
  const at = path.resolve(file)
  return path.join(fs.realpathSync(path.dirname(at)), path.basename(at))
}

function isInRepository(file) {
  const way = path.relative(fs.realpathSync(root), file)
  return !path.isAbsolute(way) && way.split(path.sep)[0] !== '..'
}

/** The same 32 bytes that crates/otc-update reads, in base64. */
function publicHalf(key) {
  const { x } = crypto.createPublicKey(key).export({ format: 'jwk' })
  return Buffer.from(x, 'base64url').toString('base64')
}

function listed(keys) {
  const lines = fs.readFileSync(keys, 'utf8').replace(/^\ufeff/, '').split(/\r?\n/)
  return lines.map((line) => line.trim()).filter((line) => line && !line.startsWith('#'))
}

async function make(file, keys) {
  if (!fs.existsSync(path.dirname(path.resolve(file)))) {
    throw new Wrong(`Klasör yok: ${path.dirname(file)}`, `There is no such folder: ${path.dirname(file)}`)
  }
  const at = real(file)
  if (isInRepository(at)) {
    throw new Wrong(
      'Gizli anahtar deponun içine yazılmaz; yanlışlıkla yayımlanabilirdi. Örneğin bir USB belleği gösterin.',
      'The private key is not written into the repository, where it could be published by mistake. Name a USB stick, for example.',
    )
  }
  if (fs.existsSync(at)) {
    throw new Wrong(`Bu dosya zaten var ve üzerine yazılmaz: ${at}`, `This file is there already and is not replaced: ${at}`)
  }
  const list = fs.readFileSync(keys, 'utf8')
  const passphrase = await newPassphrase()
  const { privateKey } = crypto.generateKeyPairSync('ed25519')
  const pem = privateKey.export({ type: 'pkcs8', format: 'pem', cipher: 'aes-256-cbc', passphrase })
  fs.writeFileSync(at, pem, { flag: 'wx', mode: 0o600 })
  // Only what can be read again is worth being trusted.
  const half = publicHalf(open(at, passphrase))
  const end = list.includes('\r\n') ? '\r\n' : '\n'
  const gap = list === '' || list.endsWith('\n') ? '' : end
  fs.appendFileSync(keys, `${gap}${half}${end}`)
  say(`Gizli anahtar: ${at}`, 'The private key')
  say(`Açık yarısı ${keys} dosyasına eklendi: ${half}`, 'The public half was added to this list')
  say(
    'Dosyanın bir kopyasını başka bir yerde, parolayı ikisinden de ayrı saklayın. Biri kaybolursa kurulu programlar yeni sürüm alamaz; ikisi birden ele geçerse başkası sizin adınıza sürüm çıkarabilir.',
    'Keep a copy of the file in another place, and the passphrase apart from both. If one is lost, the installed programs get no more updates; whoever has both can release in your name.',
  )
}

function open(file, passphrase) {
  let pem
  try {
    pem = fs.readFileSync(file, 'utf8')
  } catch (e) {
    throw new Wrong(`Anahtar dosyası okunamadı: ${e.message}`, 'Cannot read the file with the key.')
  }
  if (!pem.includes('BEGIN ENCRYPTED PRIVATE KEY')) {
    throw new Wrong(
      'Bu dosyada parolayla korunan bir anahtar yok.',
      'There is no key in this file that is protected by a passphrase.',
    )
  }
  let key
  try {
    key = crypto.createPrivateKey({ key: pem, passphrase })
  } catch {
    throw new Wrong('Parola bu anahtarı açmıyor.', 'The passphrase does not open this key.')
  }
  if (key.asymmetricKeyType !== 'ed25519') {
    throw new Wrong('Bu bir Ed25519 anahtarı değil.', 'This is no Ed25519 key.')
  }
  return key
}

/** The key, if the programs will believe it. */
async function trusted(file, keys) {
  const key = open(file, given() ?? (await hidden('Anahtarın parolası / Passphrase of the key: ')))
  if (!listed(keys).includes(publicHalf(key))) {
    throw new Wrong(
      `Bu anahtarın açık yarısı ${keys} içinde yok; programlar bu imzayı kabul etmez.`,
      'The public half of this key is not in this list, so the programs would not take its signature.',
    )
  }
  return key
}

/** One point in each line. Headings are only for people who read the file itself. */
function points(folder, version, language) {
  const file = path.join(folder, `${version}.${language}.md`)
  if (!fs.existsSync(file)) {
    throw new Wrong(`Sürüm notu eksik: ${file}`, 'These notes are missing.')
  }
  const lines = fs.readFileSync(file, 'utf8').replace(/^\ufeff/, '').split(/\r?\n/)
  const found = lines.map((line) => line.trim()).filter((line) => line && !line.startsWith('#'))
  if (!found.length) throw new Wrong(`Sürüm notu boş: ${file}`, 'These notes are empty.')
  return found.map((line) => line.replace(/^[-*]\s+/, ''))
}

function notes(folder, version) {
  if (!VERSION.test(version)) {
    throw new Wrong(`Sürüm yalnızca üç sayıdan oluşmalı: ${version}`, 'The version has to be three numbers.')
  }
  const [tr, en] = ['tr', 'en'].map((language) => points(folder, version, language))
  if (tr.length !== en.length) {
    throw new Wrong(
      `Sürüm notlarında Türkçe ${tr.length}, İngilizce ${en.length} madde var; biri unutulmuş.`,
      `The notes have ${tr.length} points in Turkish and ${en.length} in English, so one was forgotten.`,
    )
  }
  return { tr, en }
}

function today() {
  const now = new Date()
  return [now.getFullYear(), now.getMonth() + 1, now.getDate()].map((n) => String(n).padStart(2, '0')).join('-')
}

async function sign(file, setup, keys, folder) {
  const name = path.basename(setup)
  const version = name.match(/^OTCenter-(.+)-setup\.exe$/)?.[1]
  if (!version || !VERSION.test(version)) {
    throw new Wrong(
      `Dosyanın adı OTCenter-<sürüm>-setup.exe olmalı: ${name}`,
      'The name of the file has to be OTCenter-<version>-setup.exe.',
    )
  }
  const text = notes(folder, version)
  const content = fs.readFileSync(setup)
  if (!content.length || content.length > LARGEST) {
    throw new Wrong(
      `Kurulum dosyasının boyu 1 bayt ile 500 MB arasında olmalı: ${content.length}`,
      'The setup has to have between 1 byte and 500 MB.',
    )
  }
  const manifest = {
    product: 'OTCenter',
    version,
    released: today(),
    windows: {
      name,
      size: content.length,
      sha256: crypto.createHash('sha256').update(content).digest('hex'),
    },
    notes: text,
  }
  const bytes = Buffer.from(`${JSON.stringify(manifest, null, 2)}\n`)
  if (bytes.length > LONGEST) {
    throw new Wrong(
      `Bildirim ${bytes.length} bayt, en çok 64 KB olabilir. Sürüm notlarını kısaltın.`,
      'The manifest can have 64 KB at most. Shorten the notes.',
    )
  }
  const key = await trusted(file, keys)
  const signature = crypto.sign(null, bytes, key)
  const at = path.join(path.dirname(setup), `OTCenter-${version}.json`)
  fs.writeFileSync(at, bytes)
  fs.writeFileSync(`${at}.sig`, `${signature.toString('base64')}\n`)
  // What lies on the disk now is what others will look at.
  const written = Buffer.from(fs.readFileSync(`${at}.sig`, 'utf8'), 'base64')
  if (!crypto.verify(null, fs.readFileSync(at), crypto.createPublicKey(key), written)) {
    throw new Wrong('Yazılan imza bildirime uymuyor.', 'The signature on the disk does not fit the manifest.')
  }
  say(`Bildirim ve imzası yazıldı: ${path.basename(at)}, ${path.basename(at)}.sig`, 'The manifest and its signature')
}

const options = { keys: { type: 'string' }, notes: { type: 'string' } }

async function main() {
  let read
  try {
    read = parseArgs({ options, allowPositionals: true })
  } catch (e) {
    throw new Wrong(`Komut anlaşılmadı: ${e.message}`, 'The command was not understood.')
  }
  const { values, positionals } = read
  const keys = values.keys ?? path.join(import.meta.dirname, 'release-keys.txt')
  const folder = values.notes ?? path.join(root, 'docs', 'surumler')
  const [what, file, more, ...rest] = positionals
  if (what === 'new' && file && !more) return make(file, keys)
  if (what === 'sign' && more && !rest.length) return sign(file, more, keys, folder)
  if (what === 'check' && more && !rest.length) {
    notes(folder, more)
    await trusted(file, keys)
    return say(`${more} için anahtar ve sürüm notları hazır.`, 'The key and the notes are ready.')
  }
  throw new Wrong(
    'Kullanım: node installer/release-key.mjs new <dosya> | check <dosya> <sürüm> | sign <dosya> <kurulum dosyası>',
    'Usage: node installer/release-key.mjs new <file> | check <file> <version> | sign <file> <setup>',
  )
}

try {
  await main()
} catch (e) {
  if (!(e instanceof Wrong)) throw e
  console.error(e.message)
  process.exitCode = 1
}
