import { defineConfig } from 'vite';
import { resolve } from 'node:path';

// The React interface shown by the Tauri shell (src-tauri). `main.tsx` is the entry; it renders once the Rust bridge
// (src/shared/tauri-bridge.ts) has accepted the language.
export default defineConfig({
  root: resolve(import.meta.dirname, 'src'),
  base: './',
  clearScreen: false,
  server: { port: 5174, strictPort: true },
  build: { outDir: resolve(import.meta.dirname, 'out'), emptyOutDir: true },
});
