import { expect, test } from '@playwright/test';

test.beforeEach(async ({ page }) => {
	await page.route('**/media/*/video', (route) =>
		route.fulfill({ status: 200, contentType: 'video/mp4', body: '' })
	);
});

test.describe('Home and navigation', () => {
	test('search filters catalog media and opens the selected watch room', async ({ page }) => {
		await page.goto('/');

		await page.locator('.search-container input').fill('The Example Movie');
		const result = page.getByRole('link', { name: 'The Example Movie' });
		await expect(result).toHaveCount(1);
		await result.click();

		await expect(page).toHaveURL(/\/watch_room\?media=00000000-0000-0000-0000-000000000001/);
		await expect(page.locator('.film-info h2')).toHaveText('The Example Movie');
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

	test('home contacts panel matches the chat conversation height responsively', async ({ page }) => {
		await page.setViewportSize({ width: 768, height: 844 });
		await page.goto('/');

		const conversation = page.locator('.chat-container > .conversation');
		const contactsPanel = page.locator(
			'.chat-container > .contacts-sidebar.embedded .contacts-panel'
		);
		await expect(conversation).toBeVisible();
		await expect(contactsPanel).toBeVisible();

		for (const width of [768, 390]) {
			await page.setViewportSize({ width, height: 844 });
			const conversationBox = await conversation.boundingBox();
			const contactsBox = await contactsPanel.boundingBox();
			if (!conversationBox || !contactsBox) {
				throw new Error('Chat panel dimensions are unavailable');
			}
			expect(Math.abs(conversationBox.height - contactsBox.height)).toBeLessThan(1);
		}
	});

	test('home chat composer does not overlap contacts on narrow screens', async ({ page }) => {
		await page.setViewportSize({ width: 320, height: 780 });
		await page.goto('/');

		const conversation = page.locator('.chat-container > .conversation');
		const input = page.locator('.chat-input-form input');
		const emojiButton = page.locator('.chat-input-form .emoji-toggle');
		const sendButton = page.locator('.chat-input-form button[type="submit"]');
		const contactsPanel = page.locator(
			'.chat-container > .contacts-sidebar.embedded .contacts-panel'
		);

		for (const width of [320, 390]) {
			await page.setViewportSize({ width, height: 780 });
			const [conversationBox, inputBox, emojiBox, sendBox, contactsBox] =
				await Promise.all([
					conversation.boundingBox(),
					input.boundingBox(),
					emojiButton.boundingBox(),
					sendButton.boundingBox(),
					contactsPanel.boundingBox()
				]);
			if (!conversationBox || !inputBox || !emojiBox || !sendBox || !contactsBox) {
				throw new Error('Chat composer dimensions are unavailable');
			}

			expect(inputBox.x + inputBox.width).toBeLessThanOrEqual(emojiBox.x + 1);
			expect(emojiBox.x + emojiBox.width).toBeLessThanOrEqual(sendBox.x + 1);
			expect(sendBox.x + sendBox.width).toBeLessThanOrEqual(
				conversationBox.x + conversationBox.width + 1
			);
			expect(conversationBox.x + conversationBox.width).toBeLessThanOrEqual(
				contactsBox.x + 1
			);
		}
	});
});

test.describe('Movie and login flows', () => {
	test('movie watch link opens the selected film in a watch room', async ({ page }) => {
		await page.goto('/movies');
		const movie = page.getByRole('link', { name: 'The Example Movie' });
		await expect(movie).toBeVisible();
		await movie.click();

		await expect(page.locator('.film-info h2')).toHaveText('The Example Movie');
		await expect(page).toHaveURL(/\/watch_room\?media=00000000-0000-0000-0000-000000000001/);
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
		await expect(friendsPanel.getByText('Grace Hopper', { exact: true })).toBeVisible();

		await friendsPanel.getByRole('button', { name: 'Ada Lovelace' }).click();
		await friendsPanel.getByRole('menuitem', { name: 'Remove friend' }).click();
		await friendsPanel.getByRole('menuitem', { name: 'Confirm removal' }).click();
		await expect(
			friendsPanel.locator('.contact-name').filter({ hasText: 'Ada Lovelace' })
		).toHaveCount(0);
	});
});
