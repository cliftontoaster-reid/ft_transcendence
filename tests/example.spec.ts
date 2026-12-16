import { test, expect } from '@playwright/test';

test('la page d accueil charge correctement', async ({ page }) => {
  await page.goto('/');
  await expect(page.locator('body')).toBeVisible();
});
