import { defineConfig } from 'vitest/config';
import { sveltekit } from '@sveltejs/kit/vite';

export default defineConfig({
	plugins: [sveltekit()],
	test: {
		environment: 'node', // For pure JS logic testing
		include: ['src/**/*.{test,spec}.js']
	}
});
