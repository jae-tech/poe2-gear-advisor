import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

export default {
  preprocess: vitePreprocess(),
  kit: {
    // SPA mode: every route falls back to index.html, no server code.
    adapter: adapter({ fallback: 'index.html' })
  }
};
