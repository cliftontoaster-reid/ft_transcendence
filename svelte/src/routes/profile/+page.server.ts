import { error, fail, redirect } from '@sveltejs/kit';
import { Code, ConnectError } from '@connectrpc/connect';
import { userClient } from '$lib/server/grpc';
import { AgeBracket } from '$lib/proto/dionysus/user/v1/user_pb';
import { toProfile } from '$lib/server/profile';
import {
	ProfileImageFileError,
	removeProfileImage,
	saveProfileImage,
	type ProfileImageKind
} from '$lib/server/profile-image';
import { uuidToBytes } from '$lib/uuid';
import * as m from '$lib/paraglide/messages.js';
import type { Actions, PageServerLoad } from './$types';

async function discardUploadedImages(
	images: Array<{ kind: ProfileImageKind; url: string }>,
	userId: string
) {
	for (const image of images) {
		try {
			await removeProfileImage(image.url, userId, image.kind);
		} catch (cleanupError) {
			console.error('Failed to remove profile image after request failed', cleanupError);
		}
	}
}

export const load: PageServerLoad = async ({ locals, url }) => {
	if (!locals.userId) error(401, 'Not authenticated');

	try {
		const { user } = await userClient.getProfile({
			userId: { value: { value: uuidToBytes(locals.userId) } }
		});
		if (!user) error(404, 'User not found');
		return {
			profile: toProfile(user),
			setupUsername: url.searchParams.get('setup') === 'username'
		};
	} catch (e) {
		if (e instanceof ConnectError) {
			if (e.code === Code.NotFound) error(404, 'User not found');
			if (e.code === Code.Unauthenticated) error(401, 'Not authenticated');
			console.error('UserService.GetProfile failed', e);
			error(502, 'User service unavailable');
		}
		throw e;
	}
};

export const actions: Actions = {
	update: async ({ request, locals }) => {
		if (!locals.userId) error(401, 'Not authenticated');

		const data = await request.formData();
		const text = (key: string) => String(data.get(key) ?? '').trim();
		const values = {
			username: text('username'),
			display_name: text('display_name'),
			bio: text('bio'),
			avatar_url: text('avatar_url'),
			banner_url: text('banner_url'),
			age: Number(data.get('age') ?? AgeBracket.UNSPECIFIED)
		};
		const setupUsername = data.get('setup') === 'username';
		if (setupUsername && !values.username) {
			return fail(400, { message: m.profile_error_username_required(), values });
		}

		const avatarFile = data.get('avatar_file');
		const bannerFile = data.get('banner_file');
		if (typeof avatarFile === 'string' || typeof bannerFile === 'string') {
			return fail(400, { message: m.profile_error_invalid_image_file(), values });
		}
		if (bannerFile && bannerFile.size > 0 && values.banner_url) {
			return fail(400, { message: m.profile_error_banner_source_conflict(), values });
		}

		let uploadedAvatarUrl: string | undefined;
		let uploadedBannerUrl: string | undefined;
		const uploadedImages: Array<{ kind: ProfileImageKind; url: string }> = [];
		try {
			for (const kind of ['avatar', 'banner'] as const) {
				const file = kind === 'avatar' ? avatarFile : bannerFile;
				if (file && file.size > 0) {
					const url = await saveProfileImage(file, locals.userId, kind);
					uploadedImages.push({ kind, url });
					if (kind === 'avatar') uploadedAvatarUrl = url;
					else uploadedBannerUrl = url;
				}
			}
		} catch (e) {
			await discardUploadedImages(uploadedImages, locals.userId);
			if (e instanceof ProfileImageFileError) {
				return fail(400, { message: e.message, values });
			}
			throw e;
		}
		const avatarUrl = uploadedAvatarUrl ?? values.avatar_url;
		const bannerUrl = uploadedBannerUrl ?? values.banner_url;

		let user;
		try {
			({ user } = await userClient.updateProfile(
				{
					// the server rejects empty username / display name, so only send them when filled
					username: values.username || undefined,
					displayName: values.display_name || undefined,
					bio: values.bio,
					avatarUrl,
					bannerUrl,
					age: values.age
				},
				// the user is identified by metadata, never by a field the client controls
				{ headers: { 'user-id': locals.userId } }
			));
		} catch (e) {
			await discardUploadedImages(uploadedImages, locals.userId);
			if (e instanceof ConnectError) {
				if (e.code === Code.AlreadyExists) {
					return fail(409, { message: m.profile_error_username_taken(), values });
				}
				if (e.code === Code.InvalidArgument) {
					return fail(400, { message: m.profile_error_invalid_profile(), values });
				}
				console.error('UserService.UpdateProfile failed', e);
				error(502, 'User service unavailable');
			}
			throw e;
		}

		if (setupUsername) redirect(303, '/');
		return { success: true, profile: user ? toProfile(user) : undefined };
	}
};
