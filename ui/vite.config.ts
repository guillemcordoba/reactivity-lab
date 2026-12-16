import { sveltekit } from '@sveltejs/kit/vite';
import { signaliumPreset } from 'signalium/transform';
import { defineConfig } from 'vite';
import babel from 'vite-plugin-babel';

export default defineConfig({
	plugins: [
		// Signalium's async transform, so that an async `reactive` keeps
		// tracking what it reads after an `await`. Only the stores, which hold
		// those functions; the TypeScript in them is left for Svelte's plugin.
		babel({
			include: /\/src\/lib\/(profiles|chats)\/store\.svelte\.ts$/,
			babelConfig: {
				babelrc: false,
				configFile: false,
				plugins: ['@babel/plugin-syntax-typescript'],
				presets: [signaliumPreset()],
			},
		}),
		sveltekit(),
	],
	clearScreen: false,
	server: {
		port: 1420,
		strictPort: true,
	},
});
