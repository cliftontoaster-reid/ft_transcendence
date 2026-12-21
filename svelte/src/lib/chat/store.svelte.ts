import { ChatClient, type ChatEvent } from './client';
import { SvelteMap, SvelteSet } from 'svelte/reactivity';
import type {
	Message,
	ChannelSnapshot,
	UserJoined,
	UserLeft,
	MessageEdited,
	MessageDeleted
} from '$lib/proto/dionysus/chat/v1/message_pb';
import type { PlaybackState } from '$lib/proto/dionysus/playback/v1/playback_pb';
import type { UserID } from '$lib/proto/dionysus/user/v1/user_pb';
import { isUuid, uuidToBytes } from '$lib/uuid';

export interface ChatMessage {
	id: string;
	senderId: string;
	senderName: string;
	text: string;
	timestamp: Date;
	isOwn: boolean;
	repliesTo?: string;
	edited?: boolean;
}

export interface ChatChannel {
	id: string;
	name: string;
	type: 'global' | 'dm';
	participants: string[];
}

export interface KnownUser {
	id: string;
	name: string;
}

export interface WatchPlaybackState {
	positionSeconds: number;
	isPlaying: boolean;
	updatedAtUnixMs: bigint;
	revision: bigint;
}

interface PendingPlaybackUpdate {
	positionSeconds: number;
	isPlaying: boolean;
}

function uuidToString(bytes: Uint8Array): string {
	return Array.from(bytes)
		.map((b) => b.toString(16).padStart(2, '0'))
		.join('');
}

function stringToUuid(value: string): Uint8Array | undefined {
	if (isUuid(value)) return uuidToBytes(value);
	if (!/^[0-9a-fA-F]+$/.test(value) || value.length % 2 !== 0) return undefined;
	return Uint8Array.from(value.match(/.{2}/g)?.map((pair) => parseInt(pair, 16)) || []);
}

function normalizeUserId(value: string): string {
	const bytes = stringToUuid(value);
	return bytes ? uuidToString(bytes) : value.toLowerCase();
}

function userIdToString(userId: UserID | undefined): string {
	return userId?.value?.value ? uuidToString(userId.value.value) : 'unknown';
}

function createDMChannelId(userId1: string, userId2: string): string {
	const sorted = [normalizeUserId(userId1), normalizeUserId(userId2)].sort();
	return `dm:${sorted.join(':')}`;
}

export class ChatStore {
	client = new ChatClient();
	messagesByChannel = $state<Record<string, ChatMessage[]>>({});
	channels = $state<Record<string, ChatChannel>>({});
	currentChannelId = $state<string | null>(null);
	currentUserId = $state<string | null>(null);
	currentUserName = $state('Moi');
	isConnected = $state(false);
	connectionError = $state<string | null>(null);
	unsubscribe: (() => void) | null = null;
	unreadDirectMessages = $state<Record<string, boolean>>({});
	onlineUsers = $state<Record<string, boolean>>({});
	playbackStates = $state<Record<string, WatchPlaybackState>>({});
	private subscribedFriendDMs = new Map<string, string>();
	private subscribedWatchChannels = new SvelteSet<string>();
	private pendingPlaybackUpdates = new SvelteMap<string, PendingPlaybackUpdate>();
	private activeConsumers = 0;
	private connectPromise: Promise<void> | null = null;

	// Track known users by ID
	knownUsers = $state<Record<string, KnownUser>>({});

	retain() {
		this.activeConsumers++;
	}

	release() {
		this.activeConsumers = Math.max(0, this.activeConsumers - 1);
		if (this.activeConsumers === 0) this.disconnect();
	}

	async connect(userId: Uint8Array, token: string, username: string = 'Moi') {
		if (this.isConnected) return;
		if (this.connectPromise) return this.connectPromise;

		this.currentUserName = username;
		this.currentUserId = uuidToString(userId);

		this.unsubscribe = this.client.on((event) => this.handleEvent(event));

		this.connectPromise = this.client.connect(userId, token);
		try {
			await this.connectPromise;
		} catch (e) {
			this.connectionError = e instanceof Error ? e.message : 'Connection failed';
			throw e;
		} finally {
			this.connectPromise = null;
		}
	}

	setKnownUsers(users: KnownUser[]) {
		this.knownUsers = Object.fromEntries(
			users.map((user) => {
				const id = normalizeUserId(user.id);
				return [id, { ...user, id }];
			})
		);
		this.syncFriendDMSubscriptions();
		this.unreadDirectMessages = Object.fromEntries(
			Object.entries(this.unreadDirectMessages).filter(([userId]) => this.knownUsers[userId])
		);
		for (const [channelId, messages] of Object.entries(this.messagesByChannel)) {
			this.messagesByChannel[channelId] = messages.map((message) => ({
				...message,
				senderName: this.nameForUser(message.senderId)
			}));
		}
	}

	private nameForUser(userId: string): string {
		if (userId === this.currentUserId) return this.currentUserName;
		return (
			this.knownUsers[userId]?.name ??
			(userId === 'unknown' ? 'Unknown' : `User ${userId.slice(0, 8)}`)
		);
	}

	private handleEvent(event: ChatEvent) {
		switch (event.type) {
			case 'connected':
				this.isConnected = true;
				this.connectionError = null;
				this.client.joinChannel(new TextEncoder().encode('global'));
				if (
					this.currentChannelId &&
					this.currentChannelId !== 'global' &&
					!this.subscribedFriendDMs.has(this.currentChannelId) &&
					!this.currentChannelId.startsWith('watch:')
				) {
					this.client.joinChannel(new TextEncoder().encode(this.currentChannelId));
				}
				if (this.currentChannelId?.startsWith('watch:')) {
					this.subscribedWatchChannels.add(this.currentChannelId);
				}
				for (const channelId of this.subscribedWatchChannels) {
					this.client.joinChannel(new TextEncoder().encode(channelId));
				}
				this.flushPendingPlaybackUpdates();
				this.syncFriendDMSubscriptions(false);
				this.joinFriendDMChannels();
				break;

			case 'disconnected':
				this.isConnected = false;
				this.onlineUsers = {};
				break;

			case 'error':
				this.connectionError = event.error.message;
				console.error('[ChatStore] Server error:', event.error.code, event.error.message);
				break;

			case 'snapshot':
				this.handleSnapshot(event.snapshot);
				break;

			case 'playback-state':
				this.handlePlaybackState(event.playbackState);
				break;

			case 'message':
				this.handleMessage(event.message);
				break;

			case 'edited':
				this.handleEdited(event.edited);
				break;

			case 'deleted':
				this.handleDeleted(event.deleted);
				break;

			case 'joined':
				this.handleJoined(event.joined);
				break;

			case 'left':
				this.handleLeft(event.left);
				break;

			case 'pong':
				break;
		}
	}

	private handleSnapshot(snapshot: ChannelSnapshot) {
		if (!snapshot.room?.id?.value?.value) {
			return;
		}

		const channelIdBytes = snapshot.room.id.value.value;
		// Check if this is the global channel (bytes for "global")
		const globalBytes = new TextEncoder().encode('global');
		const isGlobal =
			channelIdBytes.length === globalBytes.length &&
			channelIdBytes.every((b, i) => b === globalBytes[i]);
		const channelId = isGlobal ? 'global' : new TextDecoder().decode(channelIdBytes);
		const channelName = snapshot.room.name || 'Unknown';
		const isDM = channelId.startsWith('dm:');
		if (isGlobal) {
			this.onlineUsers = Object.fromEntries(
				(snapshot.room.participant || [])
					.map((participant) => userIdToString(participant.id))
					.filter((userId) => userId !== 'unknown')
					.map((userId) => [userId, true])
			);
		}

		// Track users from participants
		for (const participant of snapshot.room.participant || []) {
			const participantId = userIdToString(participant.id);
			const participantName = participant.displayName || participant.username;
			if (!this.knownUsers[participantId]) {
				this.knownUsers[participantId] = {
					id: participantId,
					name: participantName || this.nameForUser(participantId)
				};
			}
		}

		this.channels[channelId] = {
			id: channelId,
			name: channelName,
			type: isDM ? 'dm' : 'global',
			participants:
				snapshot.room.participant?.map(
					(p) => p.displayName || p.username || userIdToString(p.id)
				) || []
		};

		if (!this.messagesByChannel[channelId]) {
			this.messagesByChannel[channelId] = [];
		}

		const messages = snapshot.recentMessages || [];
		const chatMessages: ChatMessage[] = messages.map((msg) => {
			const senderId = userIdToString(msg.senderId);
			if (!this.knownUsers[senderId]) {
				this.knownUsers[senderId] = { id: senderId, name: this.nameForUser(senderId) };
			}

			return {
				id: uuidToString(msg.id?.value?.value || new Uint8Array()),
				senderId,
				senderName: this.nameForUser(senderId),
				text: msg.message,
				timestamp: msg.createdAt
					? new Date(
							msg.createdAt.year || 0,
							(msg.createdAt.month || 1) - 1,
							msg.createdAt.day || 1,
							msg.createdAt.hours || 0,
							msg.createdAt.minutes || 0,
							msg.createdAt.seconds || 0
						)
					: new Date(),
				isOwn: userIdToString(msg.senderId) === this.currentUserId,
				repliesTo: msg.repliesTo?.value?.value ? uuidToString(msg.repliesTo.value.value) : undefined
			};
		});

		this.messagesByChannel[channelId] = chatMessages;

		if (!this.currentChannelId) {
			this.currentChannelId = channelId;
		}
	}

	private handleMessage(msg: Message) {
		if (!msg.roomId?.value?.value) return;

		const channelIdBytes = msg.roomId.value.value;
		// Check if this is the global channel (bytes for "global")
		const globalBytes = new TextEncoder().encode('global');
		const isGlobal =
			channelIdBytes.length === globalBytes.length &&
			channelIdBytes.every((b, i) => b === globalBytes[i]);
		const channelId = isGlobal ? 'global' : new TextDecoder().decode(channelIdBytes);

		const senderId = userIdToString(msg.senderId);
		const senderName = this.nameForUser(senderId);
		const dmFriendId = this.friendIdForDMChannel(channelId);

		if (!this.knownUsers[senderId]) {
			this.knownUsers[senderId] = { id: senderId, name: senderName };
		}

		if (!this.messagesByChannel[channelId]) {
			this.messagesByChannel[channelId] = [];
		}

		const chatMessage: ChatMessage = {
			id: uuidToString(msg.id?.value?.value || new Uint8Array()),
			senderId,
			senderName,
			text: msg.message,
			timestamp: msg.createdAt
				? new Date(
						msg.createdAt.year || 0,
						(msg.createdAt.month || 1) - 1,
						msg.createdAt.day || 1,
						msg.createdAt.hours || 0,
						msg.createdAt.minutes || 0,
						msg.createdAt.seconds || 0
					)
				: new Date(),
			isOwn: senderId === this.currentUserId,
			repliesTo: msg.repliesTo?.value?.value ? uuidToString(msg.repliesTo.value.value) : undefined
		};

		const messages = this.messagesByChannel[channelId] || [];
		messages.push(chatMessage);
		this.messagesByChannel[channelId] = [...messages];

		if (dmFriendId && senderId === dmFriendId && !chatMessage.isOwn) {
			if (this.currentChannelId === channelId) {
				delete this.unreadDirectMessages[dmFriendId];
			} else {
				this.unreadDirectMessages[dmFriendId] = true;
			}
		}
	}

	private handleDeleted(deleted: MessageDeleted) {
		const messageId = deleted.id?.value?.value;
		if (!messageId) return;
		const id = uuidToString(messageId);
		const roomIdBytes = deleted.roomId?.value?.value;
		const globalBytes = new TextEncoder().encode('global');
		const channelId = roomIdBytes
			? roomIdBytes.length === globalBytes.length &&
				roomIdBytes.every((byte, index) => byte === globalBytes[index])
				? 'global'
				: new TextDecoder().decode(roomIdBytes)
			: null;

		for (const [currentChannelId, messages] of Object.entries(this.messagesByChannel)) {
			if (channelId && currentChannelId !== channelId) continue;
			const remaining = messages.filter((message) => message.id !== id);
			if (remaining.length !== messages.length) {
				this.messagesByChannel[currentChannelId] = remaining;
			}
		}
	}

	private handlePlaybackState(playbackState: PlaybackState) {
		const roomIdBytes = playbackState.roomId?.value?.value;
		if (
			!roomIdBytes ||
			!Number.isFinite(playbackState.positionSeconds) ||
			playbackState.positionSeconds < 0
		) {
			return;
		}
		const channelId = new TextDecoder().decode(roomIdBytes);
		if (!channelId.startsWith('watch:')) return;

		const current = this.playbackStates[channelId];
		if (current && current.revision >= playbackState.revision) return;
		this.playbackStates[channelId] = {
			positionSeconds: playbackState.positionSeconds,
			isPlaying: playbackState.isPlaying,
			updatedAtUnixMs: playbackState.updatedAtUnixMs,
			revision: playbackState.revision
		};
	}

	private friendIdForDMChannel(channelId: string): string | null {
		if (!channelId.startsWith('dm:') || !this.currentUserId) return null;
		const participants = channelId.slice(3).split(':');
		if (participants.length !== 2) return null;
		const currentUserId = normalizeUserId(this.currentUserId);
		if (!participants.includes(currentUserId)) return null;
		const friendId = participants.find((userId) => userId !== currentUserId);
		return friendId && this.knownUsers[friendId] ? friendId : null;
	}

	private syncFriendDMSubscriptions(joinChannels = true) {
		if (!this.currentUserId) return;

		const friendIds = new Set(
			Object.keys(this.knownUsers).filter((userId) => userId !== this.currentUserId)
		);

		for (const [channelId, friendId] of this.subscribedFriendDMs) {
			if (!friendIds.has(friendId)) {
				if (this.client.isConnected) {
					this.client.leaveChannel(new TextEncoder().encode(channelId));
				}
				this.subscribedFriendDMs.delete(channelId);
				if (this.currentChannelId === channelId) this.switchToGlobalChat();
			}
		}

		for (const friendId of friendIds) {
			const channelId = createDMChannelId(this.currentUserId!, friendId);
			if (this.subscribedFriendDMs.has(channelId)) continue;
			this.subscribedFriendDMs.set(channelId, friendId);
			if (joinChannels && this.client.isConnected) {
				this.client.joinChannel(new TextEncoder().encode(channelId));
			}
		}
	}

	private joinFriendDMChannels() {
		for (const channelId of this.subscribedFriendDMs.keys()) {
			this.client.joinChannel(new TextEncoder().encode(channelId));
		}
	}

	private handleEdited(edited: MessageEdited) {
		if (!edited.id?.value?.value) return;

		const messageId = uuidToString(edited.id.value.value);

		for (const channelId of Object.keys(this.messagesByChannel)) {
			const messages = this.messagesByChannel[channelId];
			const index = messages.findIndex((m) => m.id === messageId);
			if (index !== -1) {
				messages[index] = {
					...messages[index],
					text: edited.newMessage,
					edited: true
				};
				this.messagesByChannel[channelId] = [...messages];
				break;
			}
		}
	}

	private handleJoined(joined: UserJoined) {
		if (!joined.channelId?.value?.value || !joined.user) return;

		const channelIdBytes = joined.channelId.value.value;
		const globalBytes = new TextEncoder().encode('global');
		const isGlobal =
			channelIdBytes.length === globalBytes.length &&
			channelIdBytes.every((b, i) => b === globalBytes[i]);
		const channelId = isGlobal ? 'global' : new TextDecoder().decode(channelIdBytes);

		const channel = this.channels[channelId];
		if (channel) {
			const participants = [
				...channel.participants,
				joined.user.displayName || joined.user.username || 'Unknown'
			];
			this.channels[channelId] = { ...channel, participants };
		}

		// Track the user who joined
		const userId = userIdToString(joined.user.id);
		const userName =
			joined.user.displayName ||
			joined.user.username ||
			this.knownUsers[userId]?.name ||
			this.nameForUser(userId);
		this.knownUsers[userId] = { id: userId, name: userName };
		if (channelId === 'global') this.onlineUsers[userId] = true;
	}

	private handleLeft(left: UserLeft) {
		if (!left.channelId?.value?.value || !left.userId?.value?.value) return;

		const channelIdBytes = left.channelId.value.value;
		const globalBytes = new TextEncoder().encode('global');
		const isGlobal =
			channelIdBytes.length === globalBytes.length &&
			channelIdBytes.every((b, i) => b === globalBytes[i]);
		const channelId = isGlobal ? 'global' : new TextDecoder().decode(channelIdBytes);
		const userId = uuidToString(left.userId.value.value);
		if (channelId === 'global') delete this.onlineUsers[userId];
		const channel = this.channels[channelId];
		if (channel) {
			const participants = channel.participants.filter((p) => p !== userId);
			this.channels[channelId] = { ...channel, participants };
		}
	}

	currentMessages = $derived.by(() => {
		if (!this.currentChannelId) return [];
		return this.messagesByChannel[this.currentChannelId] || [];
	});

	get currentChannelName(): string {
		if (!this.currentChannelId) return '';
		if (!this.currentChannelId.startsWith('dm:')) {
			return this.channels[this.currentChannelId]?.name ?? '';
		}
		const otherUserId = this.currentChannelId
			.slice(3)
			.split(':')
			.find((userId) => userId !== this.currentUserId);
		return otherUserId
			? (this.knownUsers[otherUserId]?.name ?? 'Direct message')
			: 'Direct message';
	}

	// Expose currentUserId for components that need it
	// currentUserId is already a $state property

	// DM channels with their participants and channel IDs
	dmChannels = $derived.by(() => {
		const channels: Array<{
			channelId: string;
			name: string;
			lastMessage: string;
			timestamp: Date;
		}> = [];
		for (const [channelId, messages] of Object.entries(this.messagesByChannel)) {
			if (channelId.startsWith('dm:') && messages.length > 0) {
				// Find the other participant (not current user)
				const otherMsg = messages.find((m) => !m.isOwn);
				if (otherMsg) {
					const lastMsg = messages[messages.length - 1];
					channels.push({
						channelId,
						name: otherMsg.senderName,
						lastMessage: lastMsg.text,
						timestamp: lastMsg.timestamp
					});
				}
			}
		}
		// Sort by timestamp descending
		return channels.sort((a, b) => b.timestamp.getTime() - a.timestamp.getTime());
	});

	sendMessage(text: string, repliesTo?: string) {
		if (!this.currentChannelId || !text.trim()) return;

		const channelId =
			this.currentChannelId === 'global'
				? new TextEncoder().encode('global')
				: new TextEncoder().encode(this.currentChannelId);

		const repliesToBytes = repliesTo ? stringToUuid(repliesTo) : undefined;
		this.client.sendMessage(channelId, text.trim(), repliesToBytes);
	}

	sendDirectMessage(userId: string, text: string) {
		if (!this.currentUserId || !this.isConnected) {
			throw new Error('Chat is not connected.');
		}

		const normalizedUserId = normalizeUserId(userId);
		if (
			normalizedUserId === this.currentUserId ||
			!this.knownUsers[normalizedUserId] ||
			!text.trim()
		) {
			throw new Error('A friend and a message are required.');
		}

		const channelId = createDMChannelId(this.currentUserId, normalizedUserId);
		const encodedChannelId = new TextEncoder().encode(channelId);
		this.client.joinChannel(encodedChannelId);
		this.client.sendMessage(encodedChannelId, text.trim());
	}

	deleteMessage(messageId: string) {
		if (!this.currentChannelId) return;

		const channelId =
			this.currentChannelId === 'global'
				? new TextEncoder().encode('global')
				: new TextEncoder().encode(this.currentChannelId);
		const messageIdBytes = stringToUuid(messageId);
		if (!messageIdBytes) return;

		this.client.deleteMessage(messageIdBytes, channelId);
	}

	joinChannel(channelId: string) {
		const encoded = new TextEncoder().encode(channelId);
		this.client.joinChannel(encoded);
		this.currentChannelId = channelId;
		if (channelId.startsWith('watch:')) {
			this.subscribedWatchChannels.add(channelId);
			this.flushPendingPlaybackUpdate(channelId);
		}
	}

	updatePlayback(channelId: string, positionSeconds: number, isPlaying: boolean) {
		if (!channelId.startsWith('watch:')) return;
		const update = { positionSeconds, isPlaying };
		if (!this.client.isConnected || !this.subscribedWatchChannels.has(channelId)) {
			this.pendingPlaybackUpdates.set(channelId, update);
			return;
		}
		this.client.sendPlaybackUpdate(new TextEncoder().encode(channelId), positionSeconds, isPlaying);
	}

	private flushPendingPlaybackUpdate(channelId: string) {
		if (!this.client.isConnected || !this.subscribedWatchChannels.has(channelId)) return;
		const update = this.pendingPlaybackUpdates.get(channelId);
		if (!update) return;
		this.client.sendPlaybackUpdate(
			new TextEncoder().encode(channelId),
			update.positionSeconds,
			update.isPlaying
		);
		this.pendingPlaybackUpdates.delete(channelId);
	}

	private flushPendingPlaybackUpdates() {
		for (const channelId of this.subscribedWatchChannels) {
			this.flushPendingPlaybackUpdate(channelId);
		}
	}

	switchToGlobalChat() {
		this.joinChannel('global');
	}

	startDM(userId: string) {
		// For DM, we create a channel ID using sorted user IDs
		if (!this.currentUserId) return;
		const normalizedUserId = normalizeUserId(userId);
		if (normalizedUserId === this.currentUserId) return;
		const channelId = createDMChannelId(this.currentUserId, normalizedUserId);
		this.joinChannel(channelId);
		delete this.unreadDirectMessages[normalizedUserId];
	}

	disconnect() {
		if (this.unsubscribe) {
			this.unsubscribe();
			this.unsubscribe = null;
		}
		this.client.disconnect();
		this.isConnected = false;
		this.subscribedWatchChannels.clear();
		this.pendingPlaybackUpdates.clear();
	}
}

export const chatStore = new ChatStore();
