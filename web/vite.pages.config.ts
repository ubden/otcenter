import { readFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'
import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig, type Plugin } from 'vite'

const at = (path: string) => fileURLToPath(new URL(path, import.meta.url))

/** Files whose address must not change, because other sites point to them. */
const FIXED = { 'paylasim.png': at('../docs/gorsel/paylasim.png') }
/** Licences that have to go with the page. Vite writes those of the scripts and does not know the fonts and the styles. */
const LICENCES = {
  'licences/mona-sans.txt': at('node_modules/@fontsource-variable/mona-sans/LICENSE'),
  'licences/ibm-plex-mono.txt': at('node_modules/@fontsource/ibm-plex-mono/LICENSE'),
  'licences/tailwindcss.txt': at('node_modules/tailwindcss/LICENSE'),
}

const fixed: Plugin = {
  name: 'fixed-files',
  apply: 'build',
  generateBundle() {
    for (const [fileName, from] of Object.entries({ ...FIXED, ...LICENCES }))
      this.emitFile({ type: 'asset', fileName, source: readFileSync(from) })
  },
}

/**
 * GitHub deletes the files of a version when the next one comes. A page that is still open then, or an old one
 * from a cache, asks for a file that is gone. If there really is another version, the page is loaded anew.
 */
const RENEW = `
      // Loads the page anew when a file is missing because a newer version of the page is out.
      ;(() => {
        const KEY = 'otcenter-renewed'
        let isAsking = false
        const renew = async () => {
          if (isAsking) return
          isAsking = true
          try {
            const entry = document.querySelector('script[type=module]').getAttribute('src')
            const answer = await fetch(location.href, { cache: 'reload' })
            const isOther = answer.ok && !(await answer.text()).includes(entry)
            if (isOther && Date.now() - sessionStorage.getItem(KEY) > 60000) {
              sessionStorage.setItem(KEY, Date.now())
              location.reload()
            }
          } catch {}
          isAsking = false
        }
        addEventListener('vite:preloadError', renew)
        addEventListener('error', (e) => /^(SCRIPT|LINK)$/.test(e.target.tagName) && renew(), true)
      })()
    `
const renewed: Plugin = {
  name: 'renewed-pages',
  apply: 'build',
  transformIndexHtml: {
    order: 'post',
    // Before the first file that may be missing. The page for wrong addresses has no script.
    handler: (html) => html.replace('<script type="module"', `<script>${RENEW}</script>\n    $&`),
  },
}

/** The project's page on GitHub: what OTCenter is, its device library, and the program itself as a demo. */
export default defineConfig({
  root: at('pages'),
  publicDir: at('public'),
  base: '/otcenter/',
  plugins: [react(), tailwindcss(), fixed, renewed],
  json: { stringify: true },
  build: {
    outDir: at('dist-pages'),
    emptyOutDir: true,
    target: 'es2023',
    chunkSizeWarningLimit: 1500,
    assetsInlineLimit: 0,
    license: { fileName: 'licences/scripts.txt' },
    rolldownOptions: {
      input: ['index', 'kutuphane/index', 'demo/index', '404'].map((page) => at(`pages/${page}.html`)),
    },
  },
  server: { port: Number(process.env.PORT ?? 5175), fs: { allow: [at('..')] } },
})
