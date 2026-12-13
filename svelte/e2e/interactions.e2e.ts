import { expect, test } from '@playwright/test';

test.describe('Home and navigation', () => {
	test('search filters colors and opens the selected color page', async ({ page }) => {
		await page.goto('/');

		await page.locator('.search-container input').fill('red');
		await expect(page.locator('.color-card')).toHaveCount(1);
		await page.locator('.color-card').click();

		await expect(page).toHaveURL(/\/colors\/red$/);
		await expect(page.locator('.color-title')).toHaveText('Red');
	});

	test('overview information dialog opens and closes', async ({ page }) => {
		await page.goto('/');

		await page.locator('.overview-container .btn.secondary').click();
		await expect(page.locator('.modal-card')).toBeVisible();
		await page.locator('.modal-card .close-btn').click();
		await expect(page.locator('.modal-card')).toHaveCount(0);
	});

	test('language menu switches the movie page between English, French and Spanish', async ({
		page
	}) => {
		await page.goto('/movies');

		await page.locator('.settings-btn').click();
		await page.getByRole('menuitem', { name: 'Français' }).click();
		await expect(page.locator('#movies-title')).toHaveText('Films');

		await page.locator('.settings-btn').click();
		await page.getByRole('menuitem', { name: 'Español' }).click();
		await expect(page.locator('#movies-title')).toHaveText('Películas');

		await page.locator('.settings-btn').click();
		await page.getByRole('menuitem', { name: 'English' }).click();
		await expect(page.locator('#movies-title')).toHaveText('Movies');
	});

	test('mobile navigation opens, navigates and closes', async ({ page }) => {
		await page.setViewportSize({ width: 390, height: 844 });
		await page.goto('/terms');

		const menuButton = page.locator('.mobile-menu-btn');
		await expect(menuButton).toBeVisible();
		await menuButton.click();
		await expect(page.locator('#mobile-nav-drawer')).toBeVisible();
		await page.locator('#mobile-nav-drawer .mobile-link').first().click();

		await expect(page.locator('#mobile-nav-drawer')).toHaveCount(0);
		await expect(page.locator('.home-layout')).toBeVisible();
	});
});

test.describe('Movie and login flows', () => {
	test('movie watch link opens the selected film in a watch room', async ({ page }) => {
		await page.goto('/movies');
		await page.locator('.watch-link').first().click();

		await expect(page.locator('.film-info h2')).toHaveText('Never Gonna Give You Up');
		await expect(page).toHaveURL(/\/watch_room\?film=never-gonna-give-you-up&room=/);
	});

	test('registration validates matching passwords before sending a request', async ({ page }) => {
		await page.goto('/login');
		await page.locator('.signup button').click();
		await page.locator('#username').fill('test-user');
		await page.locator('#email').fill('test@example.com');
		await page.locator('#password').fill('correct-password');
		await page.locator('#password-confirmation').fill('different-password');
		await page.locator('.submit-button').click();

		await expect(page.getByRole('alert')).toHaveText('Passwords do not match.');
	});

	test('login displays an authentication error from the auth service', async ({ page }) => {
		await page.route('**/auth/login', async (route) => {
			const origin = route.request().headers().origin ?? 'http://localhost:4173';
			const corsHeaders = {
				'Access-Control-Allow-Origin': origin,
				'Access-Control-Allow-Credentials': 'true',
				'Access-Control-Allow-Headers': 'content-type',
				'Access-Control-Allow-Methods': 'POST, OPTIONS'
			};

			if (route.request().method() === 'OPTIONS') {
				await route.fulfill({ status: 204, headers: corsHeaders });
				return;
			}

			await route.fulfill({
				status: 401,
				headers: corsHeaders,
				contentType: 'application/json',
				body: JSON.stringify({ message: 'Invalid test credentials.' })
			});
		});

		await page.goto('/login');
		await page.locator('#email').fill('test@example.com');
		await page.locator('#password').fill('wrong-password');
		await page.locator('.submit-button').click();

		await expect(page.getByRole('alert')).toHaveText('Invalid test credentials.');
	});
});

test.describe('Chat and friends UI', () => {
	test('emoji picker searches and inserts an emoji into the chat draft', async ({ page }) => {
		await page.goto('/');
		await page.getByRole('button', { name: 'Open emojis' }).click();

		const picker = page.getByRole('group', { name: 'Choose an emoji' });
		await expect(picker).toBeVisible();
		await picker.getByRole('searchbox', { name: 'Search emoji' }).fill('laugh');
		await expect(picker.locator('.emoji-option')).toHaveCount(3);
		await picker.locator('.emoji-option').first().click();

		await expect(page.locator('.chat-input-form input')).toHaveValue('😂');
	});

	test('friends can be added and removed from the contacts panel', async ({ page }) => {
		const friends = [
			{
				id: '00000000-0000-4000-8000-000000000001',
				username: 'ada',
				displayName: 'Ada Lovelace'
			}
		];

		await page.route('**/api/friends', async (route) => {
			const request = route.request();
			if (request.method() === 'GET') {
				await route.fulfill({ json: { friends } });
				return;
			}

			if (request.method() === 'POST') {
				const body = request.postDataJSON() as { username: string };
				const friend = {
					id: '00000000-0000-4000-8000-000000000002',
					username: body.username,
					displayName: 'Grace Hopper'
				};
				friends.push(friend);
				await route.fulfill({ json: { friend } });
				return;
			}

			if (request.method() === 'DELETE') {
				const body = request.postDataJSON() as { friendId: string };
				const index = friends.findIndex((friend) => friend.id === body.friendId);
				if (index !== -1) friends.splice(index, 1);
				await route.fulfill({ status: 204 });
				return;
			}

			await route.fulfill({ status: 405 });
		});

		await page.goto('/');
		const friendsPanel = page.getByRole('region', { name: 'Friends' });
		await expect(friendsPanel.getByText('Ada Lovelace')).toBeVisible();

		await friendsPanel.getByRole('button', { name: 'Add friend' }).click();
		await page.locator('#new-contact-username').fill('@grace');
		await page.locator('.add-contact-form button[type="submit"]').click();
		await expect(friendsPanel.getByText('Grace Hopper')).toBeVisible();

		await friendsPanel.getByRole('button', { name: 'Ada Lovelace' }).click();
		await friendsPanel.getByRole('menuitem', { name: 'Remove friend' }).click();
		await friendsPanel.getByRole('menuitem', { name: 'Confirm removal' }).click();
		await expect(
			friendsPanel.locator('.contact-name').filter({ hasText: 'Ada Lovelace' })
		).toHaveCount(0);
	});
});
