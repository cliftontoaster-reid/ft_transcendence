import { expect, test } from '@playwright/test';

test.describe('Watch Room', () => {
	test('loads the page with a room ID and visible video controls', async ({ page }) => {
		await page.goto('/watch_room');

		await expect(page).toHaveURL(
			/\/watch_room\?room=[0-9a-f]{8}-(?:[0-9a-f]{4}-){3}[0-9a-f]{12}$/i
		);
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
