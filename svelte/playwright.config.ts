import { existsSync } from 'node:fs';
import { defineConfig } from '@playwright/test';

const systemChromium = existsSync('/usr/bin/chromium') ? '/usr/bin/chromium' : undefined;

export default defineConfig({
	webServer: {
		command: 'bun run generate:proto && vite build && bunx vite preview --host 127.0.0.1 --port 4172',
		url: 'http://127.0.0.1:4172',
		timeout: 120_000,
		reuseExistingServer: !process.env.CI
	},
	testMatch: '**/*.e2e.{ts,js}',
	use: {
		baseURL: 'http://127.0.0.1:4172',
		trace: 'retain-on-failure'
	},
	projects: [
		{
			name: 'Chrome',
			use: {
				browserName: 'chromium',
				...(systemChromium ? { executablePath: systemChromium } : {})
			}
		},
		{ name: 'Firefox', use: { browserName: 'firefox' } },
		{ name: 'WebKit (Safari engine)', use: { browserName: 'webkit' } }
	]
});