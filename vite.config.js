import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

export default defineConfig({
  plugins: [svelte()],
  server: {
    proxy: {
      '/health': 'http://127.0.0.1:3000',
      '/todos': 'http://127.0.0.1:3000'
    }
  }
});
