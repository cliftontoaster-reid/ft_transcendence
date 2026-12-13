import { randomUUID } from 'node:crypto';
import { mkdir, readFile, rename, rm, writeFile } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { error } from '@sveltejs/kit';
import { isUuid } from '$lib/uuid';
import * as m from '$lib/paraglide/messages.js';

export const MAX_PROFILE_IMAGE_FILE_SIZE = 5 * 1024 * 1024;

export type ProfileImageKind = 'avatar' | 'banner';

type ProfileImageFormat = {
	contentType: string;
	extension: string;
};

const profileImageFormats: ProfileImageFormat[] = [
	{ contentType: 'image/png', extension: 'png' },
	{ contentType: 'image/jpeg', extension: 'jpg' },
	{ contentType: 'image/gif', extension: 'gif' },
	{ contentType: 'image/webp', extension: 'webp' }
];

export function detectProfileImageFormat(bytes: Uint8Array): ProfileImageFormat | null {
	if (
		bytes.length >= 8 &&
		bytes[0] === 0x89 &&
		bytes[1] === 0x50 &&
		bytes[2] === 0x4e &&
		bytes[3] === 0x47 &&
		bytes[4] === 0x0d &&
		bytes[5] === 0x0a &&
		bytes[6] === 0x1a &&
		bytes[7] === 0x0a
	) {
		return profileImageFormats[0];
	}

	if (bytes.length >= 3 && bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) {
		return profileImageFormats[1];
	}

	if (
		bytes.length >= 6 &&
		bytes[0] === 0x47 &&
		bytes[1] === 0x49 &&
		bytes[2] === 0x46 &&
		bytes[3] === 0x38 &&
		(bytes[4] === 0x37 || bytes[4] === 0x39) &&
		bytes[5] === 0x61
	) {
		return profileImageFormats[2];
	}

	if (
		bytes.length >= 12 &&
		bytes[0] === 0x52 &&
		bytes[1] === 0x49 &&
		bytes[2] === 0x46 &&
		bytes[3] === 0x46 &&
		bytes[8] === 0x57 &&
		bytes[9] === 0x45 &&
		bytes[10] === 0x42 &&
		bytes[11] === 0x50
	) {
		return profileImageFormats[3];
	}

	return null;
}

export class ProfileImageFileError extends Error {
	constructor(message: string) {
		super(message);
		this.name = 'ProfileImageFileError';
	}
}

function profileImageStorageDirectory(): string {
	return process.env.AVATAR_UPLOAD_DIR
		? resolve(process.env.AVATAR_UPLOAD_DIR)
		: resolve(process.cwd(), 'uploads');
}

function userProfileImageDirectory(userId: string, kind: ProfileImageKind): string {
	if (!isUuid(userId)) throw new Error('Invalid user ID for profile image storage');
	const storageDirectory = profileImageStorageDirectory();
	return kind === 'avatar'
		? join(storageDirectory, userId)
		: join(storageDirectory, 'banners', userId);
}

function profileImageUrlPrefix(kind: ProfileImageKind, userId: string): string {
	return `/${kind === 'avatar' ? 'avatars' : 'banners'}/${userId}/`;
}

function profileImageFilenameFromUrl(
	imageUrl: string,
	userId: string,
	kind: ProfileImageKind
): string | undefined {
	const prefix = profileImageUrlPrefix(kind, userId);
	if (!imageUrl.startsWith(prefix)) return undefined;
	const filename = imageUrl.slice(prefix.length);
	return isProfileImageFilename(filename) ? filename : undefined;
}

function isProfileImageFilename(filename: string): boolean {
	const match = /^([0-9a-f-]{36})\.(png|jpg|gif|webp)$/i.exec(filename);
	return match !== null && isUuid(match[1]);
}

export async function saveProfileImage(
	file: Pick<File, 'size' | 'arrayBuffer'>,
	userId: string,
	kind: ProfileImageKind
): Promise<string> {
	if (file.size > MAX_PROFILE_IMAGE_FILE_SIZE) {
		throw new ProfileImageFileError(m.profile_error_image_too_large());
	}

	const bytes = new Uint8Array(await file.arrayBuffer());
	const format = detectProfileImageFormat(bytes);
	if (!format) {
		throw new ProfileImageFileError(m.profile_error_invalid_image_file());
	}

	const directory = userProfileImageDirectory(userId, kind);
	await mkdir(directory, { recursive: true });

	const filename = `${randomUUID()}.${format.extension}`;
	const temporaryPath = join(directory, `${randomUUID()}.tmp`);
	const destinationPath = join(directory, filename);
	try {
		await writeFile(temporaryPath, bytes, { flag: 'wx', mode: 0o644 });
		await rename(temporaryPath, destinationPath);
	} catch (cause) {
		try {
			await rm(temporaryPath, { force: true });
		} catch (cleanupError) {
			console.error('Failed to remove incomplete profile image upload', cleanupError);
		}
		throw cause;
	}

	return `${profileImageUrlPrefix(kind, userId)}${filename}`;
}

export async function removeProfileImage(
	imageUrl: string,
	userId: string,
	kind: ProfileImageKind
): Promise<void> {
	const filename = profileImageFilenameFromUrl(imageUrl, userId, kind);
	if (!filename) return;
	await rm(join(userProfileImageDirectory(userId, kind), filename), { force: true });
}

export async function readProfileImage(
	userId: string,
	filename: string,
	kind: ProfileImageKind
): Promise<Buffer> {
	if (!isUuid(userId) || !isProfileImageFilename(filename)) {
		throw Object.assign(new Error('Profile image not found'), { code: 'ENOENT' });
	}
	return readFile(join(userProfileImageDirectory(userId, kind), filename));
}

export function profileImageContentType(filename: string): string | undefined {
	const extension = filename.split('.').at(-1)?.toLowerCase();
	return profileImageFormats.find((format) => format.extension === extension)?.contentType;
}

export async function serveProfileImage(
	kind: ProfileImageKind,
	userId: string,
	filename: string
): Promise<Response> {
	const contentType = profileImageContentType(filename);
	if (!contentType) error(404, 'Image not found');

	let image: Buffer;
	try {
		image = await readProfileImage(userId, filename, kind);
	} catch (cause) {
		if (cause && typeof cause === 'object' && 'code' in cause && cause.code === 'ENOENT') {
			error(404, 'Image not found');
		}
		throw cause;
	}

	return new Response(new Uint8Array(image), {
		headers: {
			'Content-Type': contentType,
			'Content-Length': String(image.byteLength),
			'Cache-Control': 'public, max-age=31536000, immutable',
			'X-Content-Type-Options': 'nosniff'
		}
	});
}
