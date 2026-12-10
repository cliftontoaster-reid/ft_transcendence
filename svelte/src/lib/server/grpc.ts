import { createClient } from '@connectrpc/connect';
import { createGrpcTransport } from '@connectrpc/connect-node';
import { env } from '$env/dynamic/private';
import { RecommendationService } from '$lib/proto/dionysus/recommendations/v1/recommendations_pb';
import { PlaybackService } from '$lib/proto/dionysus/playback/v1/playback_pb';
import { UserService } from '$lib/proto/dionysus/user/v1/user_pb';

// Server-side only: the browser never talks gRPC, it talks to SvelteKit.
const transport = createGrpcTransport({
	baseUrl: env.USER_SERVICE_URL ?? 'http://127.0.0.1:50052'
});

export const userClient = createClient(UserService, transport);

const recommendationTransport = createGrpcTransport({
	baseUrl: env.RECOMMENDATION_SERVICE_URL ?? 'http://127.0.0.1:50053'
});

export const recommendationClient = createClient(
	RecommendationService,
	recommendationTransport
);

const playbackTransport = createGrpcTransport({
	baseUrl: env.PLAYBACK_SERVICE_URL ?? 'http://127.0.0.1:50054'
});

export const playbackClient = createClient(PlaybackService, playbackTransport);
