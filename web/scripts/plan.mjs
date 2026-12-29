// Renders the floor plan of the demo plant: node scripts/plan.mjs
import { execFileSync } from 'node:child_process'
import { existsSync } from 'node:fs'
import { dirname, join } from 'node:path'
import { fileURLToPath, pathToFileURL } from 'node:url'

const root = join(dirname(fileURLToPath(import.meta.url)), '../..')
const file = join(root, 'crates/otc-server/assets/demo-plan')
const browser = [
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe',
  'C:/Program Files/Google/Chrome/Application/chrome.exe',
  '/usr/bin/chromium',
  '/usr/bin/google-chrome',
].find(existsSync)
if (!browser) throw new Error('no browser found')
execFileSync(browser, [
  '--headless=new', '--disable-gpu', '--hide-scrollbars', '--no-first-run', '--default-background-color=00000000',
  `--user-data-dir=${join(root, 'target/sheets/.profile-plan')}`, '--window-size=2400,1350',
  `--screenshot=${file}.png`, pathToFileURL(`${file}.svg`).href,
], { stdio: 'ignore', timeout: 60_000 })
