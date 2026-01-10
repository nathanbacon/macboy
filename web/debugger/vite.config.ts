import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';
import wasm from 'vite-plugin-wasm';
import topLevelAwait from 'vite-plugin-top-level-await';
import path from 'path';

export default defineConfig({
  plugins: [react(), wasm(), topLevelAwait()],
  server: {
    fs: {
      allow: ['..', '../../pkg'],  // Allow importing WASM from pkg/
    },
  },
  resolve: {
    alias: {
      '/pkg': path.resolve(__dirname, '../../pkg'),
    },
  },
  optimizeDeps: {
    exclude: ['macboy-wasm'],  // Don't pre-bundle WASM
  },
});
