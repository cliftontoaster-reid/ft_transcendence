import { expect, test } from '@playwright/test';

test.describe('Public pages', () => {
	test('home page renders', async ({ page }) => {
		await page.goto('/');

		await expect(page.locator('.home-layout')).toBeVisible();
	});

	test('login page renders its form', async ({ page }) => {
		await page.goto('/login');

		await expect(page.locator('.login-page')).toBeVisible();
		await expect(page.locator('#email')).toBeVisible();
		await expect(page.locator('#password')).toBeVisible();
	});

	test('terms page renders', async ({ page }) => {
		await page.goto('/terms');

		await expect(page.locator('.legal-container h1')).toBeVisible();
	});

	test('privacy page renders', async ({ page }) => {
		await page.goto('/privacy');

		await expect(page.locator('.legal-container h1')).toBeVisible();
	});

	test('movies page renders its catalog', async ({ page }) => {
		await page.goto('/movies');

		await expect(page.locator('#movies-title')).toBeVisible();
		await expect(page.locator('.movie-card')).toHaveCount(2);
	});

	test('color detail page renders', async ({ page }) => {
		await page.goto('/colors/red');

		await expect(page.locator('.color-title')).toHaveText('Red');
		await expect(page.locator('.color-preview')).toBeVisible();
	});
});

test.describe('Protected profile pages', () => {
	test('profile editor rejects unauthenticated access', async ({ page }) => {
		const response = await page.goto('/profile');

		expect(response?.status()).toBe(401);
	});

	test('public profile route rejects unauthenticated access', async ({ page }) => {
		const response = await page.goto('/profile/test-user');

		expect(response?.status()).toBe(401);
	});
});
