import { createClient } from '@connectrpc/connect';
import { createGrpcTransport } from '@connectrpc/connect-node';
import { env } from '$env/dynamic/private';
import { MediaCatalogService } from '$lib/proto/dionysus/media/v1/catalog_pb';
import { RecommendationService } from '$lib/proto/dionysus/recommendations/v1/recommendations_pb';
import { UserService } from '$lib/proto/dionysus/user/v1/user_pb';

// Server-side only: the browser never talks gRPC, it talks to SvelteKit.
const transport = createGrpcTransport({
	baseUrl: env.USER_SERVICE_URL ?? 'http://127.0.0.1:50052'
});

export const userClient = createClient(UserService, transport);

const recommendationBaseUrl = env.RECOMMENDATION_SERVICE_URL ?? 'http://127.0.0.1:50053';
const recommendationTransport = createGrpcTransport({
	baseUrl: recommendationBaseUrl
});

export const recommendationClient = createClient(
	RecommendationService,
	recommendationTransport
);

const mediaCatalogTransport = createGrpcTransport({
	baseUrl: env.MEDIA_CATALOG_SERVICE_URL ?? recommendationBaseUrl
});

export const mediaCatalogClient = createClient(MediaCatalogService, mediaCatalogTransport);
