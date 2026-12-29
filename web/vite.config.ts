import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

/** The server behind the interface; another one can be named to try the first setup on an empty plant. */
const API = process.env.OTC_API ?? 'http://127.0.0.1:8470'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // Inlined fonts would need a weaker content security policy.
  build: { target: 'es2023', chunkSizeWarningLimit: 900, assetsInlineLimit: 0 },
  server: {
    port: Number(process.env.PORT ?? 5173),
    // The server checks the Host header, so it must see its own address.
    proxy: { '/api': { target: API, ws: true, changeOrigin: true, rewriteWsOrigin: true } },
  },
})
