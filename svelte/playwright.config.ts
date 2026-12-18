import { defineConfig } from '@playwright/test';

export default defineConfig({
	webServer: {
		command: 'bun run build && bun run preview',
		port: 4173,
		reuseExistingServer: !process.env.CI,
		env: {
			MOCK_BACKENDS: '1',
			MOCK_MEDIA_CATALOG: '1'
		}
	},
	testMatch: '**/*.e2e.{ts,js}',
	use: {
		baseURL: 'http://localhost:4173',
		trace: 'retain-on-failure'
	},
	projects: [
		{ name: 'Chromium', use: { browserName: 'chromium' } },
		{ name: 'Chrome', use: { browserName: 'chromium', channel: 'chrome' } },
		{ name: 'Firefox', use: { browserName: 'firefox' } },
		{ name: 'WebKit (Safari engine)', use: { browserName: 'webkit' } }
	]
});
