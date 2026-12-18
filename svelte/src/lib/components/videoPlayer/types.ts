import type { WatchPlaybackState } from '$lib/chat/store.svelte';

export interface VideoPlayerProps {
	/** URL of the video file. */
	videoUrl: string;
	/** Image de couverture/poster */
	poster?: string;
	/** Titre affiché dans l'overlay */
	title?: string;
	playbackState?: WatchPlaybackState;
	onPlaybackChange?: (positionSeconds: number, isPlaying: boolean) => void;
}
