<script lang="ts">
	import { onDestroy } from 'svelte';
	import type { ChatMessage as ChatMessageData } from '$lib/chat/store.svelte';
	import ChatMessage from './ChatMessage.svelte';
	import * as m from '$lib/paraglide/messages.js';

	let {
		messages,
		currentUserId,
		isDirectMessage,
		channelName,
		replyingToId,
		onReply,
		onReact,
		onOpenProfile
	}: {
		messages: ChatMessageData[];
		currentUserId: string | null;
		isDirectMessage: boolean;
		channelName: string;
		replyingToId: string | null;
		onReply: (message: ChatMessageData) => void;
		onReact: (message: ChatMessageData, emoji: string, existingReplyId?: string) => void;
		onOpenProfile: (userId: string) => void;
	} = $props();

	let messagesElement: HTMLDivElement | null = null;
	let scrollTimeout: ReturnType<typeof setTimeout> | undefined;
	let reactionPickerMessageId = $state<string | null>(null);
	let hoveredReaction = $state<{ messageId: string; emoji: string } | null>(null);

	function scrollToBottom() {
		if (messagesElement) {
			messagesElement.scrollTop = messagesElement.scrollHeight;
		}
	}

	function getReplies(messageId: string) {
		return messages.filter((candidate) => candidate.repliesTo === messageId);
	}

	function isEmojiReply(text: string) {
		return /^(?:[\p{Extended_Pictographic}\p{Emoji_Presentation}\uFE0F\u200D\p{Emoji_Modifier}\p{Regional_Indicator}\u20E3]+|[#*0-9]\uFE0F?\u20E3)$/u.test(
			text.trim()
		);
	}

	function getMessage(messageId: string | undefined) {
		return messageId ? messages.find((candidate) => candidate.id === messageId) : undefined;
	}

	function getGroupedReactions(messageId: string) {
		const reactions = getReplies(messageId).filter((reply) => isEmojiReply(reply.text));
		const grouped: Record<string, number> = {};
		for (const reaction of reactions) {
			grouped[reaction.text] = (grouped[reaction.text] || 0) + 1;
		}
		return grouped;
	}

	function getUsersForReaction(messageId: string, emoji: string) {
		return getReplies(messageId)
			.filter((reply) => isEmojiReply(reply.text) && reply.text.trim() === emoji)
			.map((reply) => reply.senderName);
	}

	function getUserReactionReply(messageId: string, emoji: string) {
		if (!currentUserId) return undefined;
		return getReplies(messageId).find(
			(reply) =>
				reply.senderId === currentUserId && isEmojiReply(reply.text) && reply.text.trim() === emoji
		);
	}

	function hasUserReacted(messageId: string, emoji: string) {
		return !!getUserReactionReply(messageId, emoji);
	}

	function toggleReactionPicker(messageId: string) {
		reactionPickerMessageId = reactionPickerMessageId === messageId ? null : messageId;
	}

	$effect(() => {
		messages;
		scrollTimeout = setTimeout(scrollToBottom, 0);
	});

	onDestroy(() => {
		if (scrollTimeout !== undefined) clearTimeout(scrollTimeout);
	});
</script>

<div class="chat-messages" aria-live="polite" role="log" bind:this={messagesElement}>
	{#if messages.length === 0}
		<p class="empty-chat">
			{isDirectMessage && channelName !== m.chat_general_channel_name()
				? m.chat_empty_dm({ channel: channelName })
				: m.chat_empty_general()}
		</p>
	{:else}
		{#each messages.filter((message) => !message.repliesTo || !isEmojiReply(message.text)) as message (message.id)}
			<div class="message-group" class:own={message.isOwn} class:other={!message.isOwn}>
				<ChatMessage
					{message}
					repliedTo={getMessage(message.repliesTo)}
					isOwn={message.isOwn}
					isEmojiPickerOpen={reactionPickerMessageId === message.id}
					isReplying={replyingToId === message.id}
					onToggleEmojiPicker={() => toggleReactionPicker(message.id)}
					onReply={() => onReply(message)}
					onReact={(emoji: string) =>
						onReact(message, emoji, getUserReactionReply(message.id, emoji)?.id)}
					onOpenProfile={() => onOpenProfile(message.senderId)}
				/>

				{#if Object.keys(getGroupedReactions(message.id)).length > 0}
					<div class="reactions" class:own={message.isOwn} class:other={!message.isOwn}>
						{#each Object.entries(getGroupedReactions(message.id)) as [emoji, count] (emoji)}
							<div
								class="reaction-wrapper"
								role="group"
								onmouseenter={() => (hoveredReaction = { messageId: message.id, emoji })}
								onmouseleave={() => (hoveredReaction = null)}
							>
								<button
									type="button"
									class="emoji-pill"
									class:reacted={hasUserReacted(message.id, emoji)}
									aria-label={m.chat_reaction_label({ emoji, count })}
									onfocus={() => (hoveredReaction = { messageId: message.id, emoji })}
									onblur={() => (hoveredReaction = null)}
									onclick={() =>
										onReact(message, emoji, getUserReactionReply(message.id, emoji)?.id)}
								>
									<span>{emoji}</span>
									{#if count > 1}
										<span class="reaction-count">{count}</span>
									{/if}
								</button>

								{#if hoveredReaction?.messageId === message.id && hoveredReaction?.emoji === emoji}
									<div class="reaction-popover" role="tooltip">
										<span class="popover-title">{m.chat_reaction_users({ emoji })}</span>
										<ul>
											{#each getUsersForReaction(message.id, emoji) as senderName}
												<li>{senderName}</li>
											{/each}
										</ul>
									</div>
								{/if}
							</div>
						{/each}
					</div>
				{/if}
			</div>
		{/each}
	{/if}
</div>

<style>
	.chat-messages {
		display: flex;
		flex: 1;
		flex-direction: column;
		gap: 0.75rem;
		min-height: 0;
		overflow-y: auto;
		padding: 1rem;
	}

	.empty-chat {
		align-self: center;
		margin: auto 0;
		color: #71717a;
		font-size: 0.85rem;
		text-align: center;
	}

	.message-group {
		display: flex;
		width: 100%;
		flex-direction: column;
		gap: 0.35rem;
	}

	.message-group.own {
		align-items: flex-end;
	}

	.message-group.other {
		align-items: flex-start;
	}

	.reactions {
		display: flex;
		max-width: 80%;
		flex-wrap: wrap;
		gap: 0.35rem;
		margin-top: 0.25rem;
	}

	.reactions.own {
		align-self: flex-end;
		justify-content: flex-end;
	}

	.reactions.other {
		align-self: flex-start;
		justify-content: flex-start;
	}

	.emoji-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
		padding: 0.2rem 0.55rem;
		border: 1px solid #52525b;
		border-radius: 999px;
		background: #27272a;
		color: #ffffff;
		font-size: 0.9rem;
		line-height: 1.2;
		cursor: pointer;
		transition:
			border-color 0.15s ease,
			background-color 0.15s ease;
	}

	.emoji-pill:hover {
		border-color: #ffad5c;
		background: #35242b;
	}

	.emoji-pill.reacted {
		border-color: #ffad5c;
		background: #35242b;
	}

	.reaction-count {
		font-size: 0.75rem;
		font-weight: 600;
		color: #e4e4e7;
	}

	.reaction-wrapper {
		position: relative;
		display: inline-flex;
		z-index: 0;
		anchor-name: --reaction-anchor;
		anchor-scope: --reaction-anchor;
	}

	.reaction-wrapper:hover,
	.reaction-wrapper:focus-within {
		z-index: 9999;
	}

	.reaction-popover {
		position: absolute;
		bottom: calc(100% + 6px);
		left: 50%;
		transform: translateX(-50%);
		min-width: max-content;
		background: #18181b;
		border: 1px solid #ffad5c;
		border-radius: 6px;
		padding: 0.5rem;
		color: #ffffff;
		box-shadow: 0 6px 18px rgb(0 0 0 / 45%);
		z-index: 10000;
		pointer-events: none;
	}

	@supports (position-anchor: --reaction-anchor) and (anchor-scope: --reaction-anchor) {
		.reaction-popover {
			position: fixed;
			position-anchor: --reaction-anchor;
			top: anchor(top);
			bottom: auto;
			left: anchor(center);
			transform: translate(-50%, calc(-100% - 6px));
			position-try-fallbacks: flip-block;
		}
	}

	.popover-title {
		display: block;
		font-size: 0.75rem;
		font-weight: 600;
		color: #a1a1aa;
		margin-bottom: 0.35rem;
		border-bottom: 1px solid #27272a;
		padding-bottom: 0.25rem;
	}

	.reaction-popover ul {
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: 0.85rem;
		color: #f4f4f5;
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
	}
</style>
