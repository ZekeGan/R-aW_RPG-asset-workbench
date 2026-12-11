import { defineConfig } from 'vite';
import { resolve } from 'node:path';

// The same React renderer as Electron, served to the Tauri shell. `src.tsx` installs the
// Tauri bridge when it runs inside Tauri, so components keep using window.catalog etc.
export default defineConfig({
  root: resolve(import.meta.dirname, 'src/renderer'),
  base: './',
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: { outDir: resolve(import.meta.dirname, 'out/tauri'), emptyOutDir: true },
});
