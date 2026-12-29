import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  // Inlined fonts would need a weaker content security policy.
  build: { target: 'es2023', chunkSizeWarningLimit: 900, assetsInlineLimit: 0 },
  server: {
    port: 5173,
    // The server checks the Host header, so it must see its own address.
    proxy: { '/api': { target: 'http://127.0.0.1:8470', ws: true, changeOrigin: true, rewriteWsOrigin: true } },
  },
})
