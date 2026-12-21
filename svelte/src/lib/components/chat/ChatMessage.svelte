<script lang="ts">
	import type { ChatMessage as ChatMessageData } from '$lib/chat/store.svelte';
	import { getLocale } from '$lib/paraglide/runtime.js';
	import * as m from '$lib/paraglide/messages.js';
	import EmojiPicker from './EmojiPicker.svelte';

	let {
		message,
		repliedTo,
		isOwn,
		isEmojiPickerOpen,
		isReplying,
		onToggleEmojiPicker,
		onReply,
		onReact,
		onOpenProfile
	}: {
		message: ChatMessageData;
		repliedTo?: ChatMessageData;
		isOwn: boolean;
		isEmojiPickerOpen: boolean;
		isReplying: boolean;
		onToggleEmojiPicker: () => void;
		onReply: () => void;
		onReact: (emoji: string) => void;
		onOpenProfile: () => void;
	} = $props();

	let reactionButton = $state<HTMLButtonElement | null>(null);
	let emojiSearchQuery = $state('');

	function selectReaction(emoji: string) {
		onReact(emoji);
		onToggleEmojiPicker();
		emojiSearchQuery = '';
	}

	const pickerId = $derived(`reaction-emoji-picker-${message.id}`);
	const messageParts = $derived(message.text.split(/(https?:\/\/[^\s]+)/g));
	const dateLocale = $derived.by(() => {
		const locale = getLocale();
		if (locale === 'fr') return 'fr-FR';
		if (locale === 'es') return 'es-ES';
		return 'en-US';
	});
</script>

<div
	class="message"
	class:user={isOwn}
	class:other={!isOwn}
	class:edited={message.edited}
	class:replying={isReplying}
>
	{#if !isOwn && message.senderId !== 'unknown'}
		<button class="sender sender-link" type="button" onclick={onOpenProfile}>
			{message.senderName}
		</button>
	{:else}
		<span class="sender">{message.senderName}</span>
	{/if}
	{#if repliedTo}
		<div class="reply-context">
			<span class="reply-context-sender">{repliedTo.senderName}</span>
			<span class="reply-context-text">{repliedTo.text}</span>
		</div>
	{/if}
	<p class="message-text">
		{#each messageParts as part, index (`${index}-${part}`)}
			{#if /^https?:\/\//i.test(part)}
				<a href={part} target="_blank" rel="noopener noreferrer">{part}</a>
			{:else}
				{part}
			{/if}
		{/each}
	</p>
	{#if message.edited}
		<span class="edited-badge">{m.chat_message_edited_badge()}</span>
	{/if}
	<span class="timestamp">
		{message.timestamp.toLocaleString(dateLocale, {
			day: '2-digit',
			month: '2-digit',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		})}
	</span>
	<div class="message-actions">
		<button
			bind:this={reactionButton}
			type="button"
			aria-label={m.chat_message_reaction_choose_label()}
			title={m.chat_message_react_title()}
			aria-expanded={isEmojiPickerOpen}
			aria-controls={isEmojiPickerOpen ? pickerId : undefined}
			onclick={onToggleEmojiPicker}
		>
			☺
		</button>
		<button
			type="button"
			aria-label={m.chat_message_reply_label()}
			title={m.chat_message_reply_title()}
			aria-pressed={isReplying}
			onclick={onReply}
		>
			↩
		</button>
	</div>
	<EmojiPicker
		open={isEmojiPickerOpen}
		anchor={reactionButton}
		{pickerId}
		bind:query={emojiSearchQuery}
		onSelect={selectReaction}
		onClose={onToggleEmojiPicker}
	/>
</div>

<style>
	.message {
		position: relative;
		max-width: 80%;
		padding: 0.75rem 1rem;
		border-radius: 8px;
		font-size: 0.9rem;
		line-height: 1.4;
		animation: fadeIn 0.2s ease-out;
	}

	.message.other {
		align-self: flex-start;
		border-bottom-left-radius: 2px;
		background: #27272a;
		color: #e4e4e7;
	}

	.message.user {
		align-self: flex-end;
		border-bottom-right-radius: 2px;
		background: #8f015f;
		color: #ffffff;
	}

	.message.edited {
		opacity: 0.9;
	}

	.sender {
		display: block;
		margin-bottom: 0.25rem;
		font-size: 0.7rem;
		font-weight: 500;
		opacity: 0.7;
	}

	.sender-link {
		padding: 0;
		border: 0;
		background: transparent;
		color: inherit;
		text-align: left;
		cursor: pointer;
	}

	.sender-link:hover,
	.sender-link:focus-visible {
		opacity: 1;
		text-decoration: underline;
	}

	.reply-context {
		display: flex;
		flex-direction: column;
		gap: 0.1rem;
		margin-bottom: 0.45rem;
		padding: 0.35rem 0.55rem;
		border-left: 3px solid currentColor;
		border-radius: 3px;
		background: rgb(0 0 0 / 18%);
	}

	.reply-context-sender {
		font-size: 0.7rem;
		font-weight: 600;
		opacity: 0.75;
	}

	.reply-context-text {
		display: -webkit-box;
		overflow: hidden;
		-webkit-box-orient: vertical;
		-webkit-line-clamp: 2;
		font-size: 0.8rem;
		opacity: 0.85;
		overflow-wrap: anywhere;
		white-space: pre-wrap;
	}

	.message-text {
		margin: 0;
		white-space: pre-wrap;
		word-wrap: break-word;
	}

	.message-text a {
		color: inherit;
		text-decoration: underline;
		overflow-wrap: anywhere;
	}

	.edited-badge {
		margin-left: 0.5rem;
		font-size: 0.6rem;
		letter-spacing: 0.5px;
		opacity: 0.6;
		text-transform: uppercase;
	}

	.timestamp {
		display: block;
		margin-top: 0.25rem;
		font-size: 0.6rem;
		opacity: 0.5;
		text-align: right;
	}

	.message-actions {
		position: absolute;
		top: -1.8rem;
		right: 0;
		z-index: 1;
		display: none;
		gap: 0.25rem;
		padding: 0.2rem;
		border: 1px solid #3f3f46;
		border-radius: 0.4rem;
		background: #27272a;
	}

	.message:hover .message-actions,
	.message:focus-within .message-actions {
		display: flex;
	}

	.message.replying .message-actions {
		display: flex;
	}

	.message-actions button {
		padding: 0.2rem 0.35rem;
		border: 0;
		background: transparent;
		color: #a1a1aa;
		cursor: pointer;
		line-height: 1;
	}

	.message-actions button:first-child {
		font-size: 1.25rem;
	}

	.message-actions button:hover,
	.message-actions button:focus-visible {
		color: #ffad5c;
	}

	.message.replying .message-actions button[aria-pressed='true'] {
		border-radius: 0.25rem;
		background: #ffad5c;
		color: #170e08;
		box-shadow: inset 0 2px 3px rgb(0 0 0 / 35%);
		transform: translateY(1px);
	}

	@keyframes fadeIn {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}
</style>
