import { defineConfig } from '@playwright/test';

const PORT = 8123;
/** One address may register only so many accounts, so every browser has its own. */
const visitor = (address: string) => ({ extraHTTPHeaders: { 'X-Forwarded-For': address } });

// Tests the built app the way it is deployed: served by the backend, with an empty database.
export default defineConfig({
	testDir: 'e2e',
	timeout: 60_000,
	fullyParallel: true,
	workers: 4,
	use: {
		baseURL: `http://127.0.0.1:${PORT}`,
		viewport: { width: 1600, height: 1000 },
		screenshot: 'only-on-failure'
	},
	projects: [
		{
			name: 'chromium',
			// an installed browser, so that none has to be downloaded; e.g. BROWSER_CHANNEL=chrome
			use: { channel: process.env.BROWSER_CHANNEL ?? 'msedge', ...visitor('10.0.0.1') }
		},
		{
			// what iPhones have; needs `npx playwright install webkit`
			name: 'webkit',
			// a service worker there hides requests from the tests
			use: { browserName: 'webkit', serviceWorkers: 'block', ...visitor('10.0.0.2') },
			// real gestures and notifications can be made only in Chromium
			grepInvert: /@chromium/
		}
	],
	webServer: {
		command:
			'npm run build && cd .. && cargo build --release && rm -f target/e2e.db* && exec ./target/release/slovosled',
		env: {
			ADDRESS: `127.0.0.1:${PORT}`,
			DATABASE: 'target/e2e.db',
			RUST_LOG: 'info',
			CLAIM_SECONDS: '4'
		},
		url: `http://127.0.0.1:${PORT}`,
		timeout: 180_000
	}
});
