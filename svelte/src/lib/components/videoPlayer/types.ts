export interface PlayerTrack {
  src: string;
  label: string;
  srclang: string;
  default?: boolean;
}

export interface VideoPlayerProps {
  /** Video file URL (HLS, MP4, etc.) */
  src: string;
  /** Cover image / poster */
  poster?: string;
  /** Title displayed in the overlay */
  title?: string;
  /** Optional subtitles */
  tracks?: PlayerTrack[];
  /** Automatically start playback */
  autoplay?: boolean;
  /** Callback for the Back button, when present */
  onBack?: () => void;
  /** Event fired when the video ends */
  onEnded?: () => void;
}