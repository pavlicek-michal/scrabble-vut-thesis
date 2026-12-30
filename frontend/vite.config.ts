import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

export default defineConfig({
	plugins: [
		sveltekit({
			// a single page app, served by the backend
			adapter: adapter({ fallback: 'index.html', precompress: true })
		})
	],
	server: {
		proxy: { '/api': { target: 'http://127.0.0.1:8000', ws: true } }
	},
	test: {
		include: ['src/**/*.test.ts']
	}
});
