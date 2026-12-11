import { defineConfig } from 'vite';
import { resolve } from 'node:path';

// The React interface shown by the Tauri shell (src-tauri). `src.tsx` installs the bridge to the
// Rust commands before rendering.
export default defineConfig({
  root: resolve(import.meta.dirname, 'src'),
  base: './',
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: { outDir: resolve(import.meta.dirname, 'out'), emptyOutDir: true },
});
