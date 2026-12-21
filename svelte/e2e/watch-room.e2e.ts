import { expect, test } from '@playwright/test';

test.beforeEach(async ({ page }) => {
	await page.route('**/media/*/video', (route) =>
		route.fulfill({ status: 200, contentType: 'video/mp4', body: '' })
	);
});

test.describe('Watch Room', () => {
	test('loads the page with a room ID and visible video controls', async ({ page }) => {
		await page.goto('/watch_room?media=00000000-0000-0000-0000-000000000001');

		await expect(page).toHaveURL(/\/watch_room\?media=00000000-0000-0000-0000-000000000001&room=[0-9a-f-]{36}$/i);
		await expect(page.getByRole('heading', { name: 'Watch Room', exact: true })).toBeVisible();
		await expect(page.locator('video')).toBeVisible();
		await expect(page.getByRole('button', { name: 'Toggle fullscreen' })).toBeVisible();
	});

	test('hides and restores the contacts sidebar', async ({ page }) => {
		await page.goto('/watch_room');

		const layout = page.locator('.watch-layout');

		await expect(layout).not.toHaveClass(/contacts-hidden/);
		await page.getByRole('button', { name: 'Hide contacts' }).click();
		await expect(layout).toHaveClass(/contacts-hidden/);
		await page.getByRole('button', { name: 'Show contacts' }).click();
		await expect(layout).not.toHaveClass(/contacts-hidden/);
	});
});
