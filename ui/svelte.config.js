// Tauri has no server: adapter-static with an index.html fallback runs the app as an SPA.
import adapter from '@sveltejs/adapter-static';
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

/** @type {import('@sveltejs/kit').Config} */
const config = {
	preprocess: vitePreprocess(),
	// `await` in components and `$derived`, with `<svelte:boundary>` for loading.
	compilerOptions: { experimental: { async: true } },
	kit: {
		adapter: adapter({ fallback: 'index.html' }),
	},
};

export default config;
