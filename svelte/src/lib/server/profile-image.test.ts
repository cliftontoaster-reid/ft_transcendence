import { File } from 'node:buffer';
import { mkdtemp, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { describe, expect, it } from 'vitest';
import { detectProfileImageFormat, readProfileImage, saveProfileImage } from './profile-image';

describe('detectProfileImageFormat', () => {
	it('recognizes image formats from their file signatures', () => {
		expect(
			detectProfileImageFormat(
				Uint8Array.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a])
			)
		).toEqual({ contentType: 'image/png', extension: 'png' });
		expect(
			detectProfileImageFormat(
				Uint8Array.from([0x52, 0x49, 0x46, 0x46, 0x00, 0x00, 0x00, 0x00, 0x57, 0x45, 0x42, 0x50])
			)
		).toEqual({ contentType: 'image/webp', extension: 'webp' });
	});

	it('rejects unknown and incomplete file signatures', () => {
		expect(detectProfileImageFormat(Uint8Array.from([0x89, 0x50, 0x4e]))).toBeNull();
		expect(detectProfileImageFormat(Uint8Array.from([0x3c, 0x73, 0x76, 0x67]))).toBeNull();
	});

	it('stores accepted images in separate account image directories', async () => {
		const directory = await mkdtemp(join(tmpdir(), 'profile-image-test-'));
		const previousUploadDirectory = process.env.AVATAR_UPLOAD_DIR;
		process.env.AVATAR_UPLOAD_DIR = directory;
		const userId = '7a82b57d-11e2-42d7-b659-53e64f25f19a';
		const image = Uint8Array.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]);

		try {
			const avatarUrl = await saveProfileImage(new File([image], 'avatar.png'), userId, 'avatar');
			const avatarFilename = avatarUrl.split('/').at(-1)!;
			const bannerUrl = await saveProfileImage(new File([image], 'banner.png'), userId, 'banner');
			const bannerFilename = bannerUrl.split('/').at(-1)!;

			expect(avatarUrl).toMatch(new RegExp(`^/avatars/${userId}/[0-9a-f-]+\\.png$`));
			expect(bannerUrl).toMatch(new RegExp(`^/banners/${userId}/[0-9a-f-]+\\.png$`));
			expect(await readProfileImage(userId, avatarFilename, 'avatar')).toEqual(Buffer.from(image));
			expect(await readProfileImage(userId, bannerFilename, 'banner')).toEqual(Buffer.from(image));
		} finally {
			if (previousUploadDirectory === undefined) delete process.env.AVATAR_UPLOAD_DIR;
			else process.env.AVATAR_UPLOAD_DIR = previousUploadDirectory;
			await rm(directory, { recursive: true, force: true });
		}
	});
});
