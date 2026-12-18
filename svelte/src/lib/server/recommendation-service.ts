import { toSuggestion, type Suggestion } from '$lib/recommendations';
import { recommendationClient } from '$lib/server/grpc';
import { MOCK_SUGGESTIONS, shouldMockBackends } from '$lib/server/mock';
import { uuidToBytes } from '$lib/uuid';

export async function getTrendingSuggestions(limit: number): Promise<Suggestion[]> {
	if (shouldMockBackends()) return MOCK_SUGGESTIONS.slice(0, limit);

	const response = await recommendationClient.getTrending({ limit });
	return response.items.map(toSuggestion);
}

export async function getForUserSuggestions(userId: string, limit: number): Promise<Suggestion[]> {
	if (shouldMockBackends()) return MOCK_SUGGESTIONS.slice(0, limit);

	const response = await recommendationClient.getForUser({
		userId: { value: uuidToBytes(userId) },
		limit
	});
	return response.items.map(toSuggestion);
}
