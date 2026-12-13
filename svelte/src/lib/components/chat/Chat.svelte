
<script lang="ts">

// le fichier chat est répartie sur plusieurs composants pour une meilleure organisation et réutilisabilité. 
// Le composant principal `Chat.svelte` gère l'état global du chat, y compris la connexion, l'envoi de messages, 
// et la gestion des messages directs. Il utilise des composants enfants tels que `MessageList` pour afficher les messages,
//  `MessageComposer` pour composer de nouveaux messages, et `ContactsSidebar` pour afficher les contacts disponibles pour 
// les messages directs.



	// Importation des composants et des modules nécessaires
	import ContactsSidebar from '../Contacts_sidebar.svelte';
	import { chatStore, type ChatMessage } from '$lib/chat/store.svelte';
	import MessageList from './MessageList.svelte';
	import MessageComposer from './MessageComposer.svelte';
	import * as m from '$lib/paraglide/messages.js';
	import { bytesToUuid, isUuid, uuidToBytes } from '$lib/uuid';
	import type { Profile } from '$lib/profile';
	// onMount et onDestroy sont des fonctions du cycle de vie de Svelte qui permettent d'exécuter du code
	//  lorsque le composant est monté ou détruit.
	import { onMount, onDestroy } from 'svelte';

	// let correspond à une variable réactive dans Svelte.
	// Les variables réactives sont automatiquement mises à jour lorsque leur valeur change,
	// et elles déclenchent une mise à jour du DOM si elles sont utilisées dans le template du composant.
	let {
		variant = 'home', // la variable est une string qui peut être soit 'home' soit 'watch-room', et elle détermine le style et le comportement du chat.
		directMessageContact = null, // la variable est une string ou null, et elle représente le contact avec lequel l'utilisateur a ouvert une conversation directe, pour les messages en privé.
		groupChannelId = null,
		roomInviteUrl = null,
		onBackToGlobalChat,
		onDirectMessage
	}: {
		variant?: 'home' | 'watch-room';
		directMessageContact?: string | null;
		groupChannelId?: string | null;
		roomInviteUrl?: string | null;
		onBackToGlobalChat?: () => void;
		onDirectMessage?: (contact: string) => void;
	} = $props();

	let inputMessage = $state('');
	let isInitialized = $state(false);
	let isEmojiPickerOpen = $state(false);
	let emojiSearchQuery = $state('');

	let replyTo = $state<{ id: string; senderName: string; text: string } | null>(null);
	let friends = $state<Friend[]>([]);
	let friendsRefreshKey = $state(0);
	let profilePreview = $state<Profile | null>(null);
	let profileLoading = $state(false);
	let profileError = $state('');
	let isAddingFriend = $state(false);
	let joinedWatchChannelId: string | null = null;

	interface Friend {
		id: string;
		username: string;
		displayName: string;
	}

	function startReply(msg: { id: string; senderName: string; text: string }) {
		replyTo = { id: msg.id, senderName: msg.senderName, text: msg.text };
	}

	// Derived state from store
	const messages = $derived(chatStore.currentMessages);
	const currentChannelName = $derived(
		!!groupChannelId &&
			chatStore.currentChannelId === groupChannelId &&
			variant === 'watch-room'
			? m.chat_watchroom_group_name()
			: chatStore.currentChannelId === 'global'
				? m.chat_general_channel_name()
				: chatStore.currentChannelName || m.chat_general_channel_name()
	);
	const isDM = $derived(chatStore.currentChannelId?.startsWith('dm:') ?? false);
	const isConnected = $derived(chatStore.isConnected);
	const myUserId = $derived(chatStore.currentUserId);
	const isPreviewSelf = $derived(
		!!profilePreview &&
			normalizeId(profilePreview.id) === normalizeId(myUserId ?? '')
	);
	const previewUserId = $derived(profilePreview?.id ?? '');
	const isPreviewFriend = $derived(
		!!previewUserId &&
			friends.some((friend) => normalizeId(friend.id) === normalizeId(previewUserId))
	);

	function normalizeId(id: string) {
		return id.replaceAll('-', '').toLowerCase();
	}

	function canonicalUserId(id: string): string | null {
		if (isUuid(id)) return id;
		if (!/^[0-9a-f]{32}$/i.test(id)) return null;
		const bytes = Uint8Array.from(id.match(/.{2}/g) ?? [], (pair) =>
			parseInt(pair, 16)
		);
		return bytesToUuid(bytes);
	}

	async function initChat() {
		if (isInitialized) return;

		try {
			const response = await fetch('/api/chat/identity');
			const identity = (await response.json().catch(() => null)) as
				| { userId?: unknown; displayName?: unknown; message?: unknown }
				| null;
			if (!response.ok || !identity || typeof identity.userId !== 'string') {
				throw new Error(
					identity?.message && typeof identity.message === 'string'
						? identity.message
						: 'Sign in to use chat.'
				);
			}
			const displayName =
				typeof identity.displayName === 'string' && identity.displayName.trim()
					? identity.displayName
					: m.chat_me_name();
			await chatStore.connect(uuidToBytes(identity.userId), '', displayName);
			isInitialized = true;

			// If we have a direct message contact, start DM
			if (directMessageContact) {
				chatStore.startDM(directMessageContact);
			}
		} catch (e) {
			chatStore.connectionError = e instanceof Error ? e.message : 'Chat connection failed.';
			console.error('Failed to connect to chat:', e);
		}
	}

	function updateFriends(nextFriends: Friend[]) {
		friends = nextFriends;
		chatStore.setKnownUsers(
			nextFriends.map((friend) => ({
				id: friend.id,
				name: friend.displayName || friend.username
			}))
		);
	}

	async function openProfile(userId: string) {
		const canonicalId = canonicalUserId(userId);
		if (!canonicalId || normalizeId(canonicalId) === normalizeId(myUserId ?? '')) return;

		profilePreview = null;
		profileError = '';
		profileLoading = true;
		try {
			const response = await fetch(`/api/profile/${encodeURIComponent(canonicalId)}`);
			const body = (await response.json().catch(() => null)) as
				| { profile?: Profile; message?: string }
				| null;
			if (!response.ok || !body?.profile) {
				throw new Error(body?.message || m.chat_profile_load_error());
			}
			profilePreview = body.profile;
		} catch (error) {
			profileError = error instanceof Error ? error.message : m.chat_profile_load_error();
		} finally {
			profileLoading = false;
		}
	}

	async function addPreviewFriend() {
		if (!profilePreview?.username || isPreviewSelf || isPreviewFriend) return;

		isAddingFriend = true;
		profileError = '';
		try {
			const response = await fetch('/api/friends', {
				method: 'POST',
				headers: { 'Content-Type': 'application/json' },
				body: JSON.stringify({ username: profilePreview.username })
			});
			const body = (await response.json().catch(() => null)) as
				| { friend?: Friend; message?: string }
				| null;
			if (!response.ok || !body?.friend) {
				throw new Error(body?.message || m.contacts_error_add_failed());
			}
			updateFriends([...friends, body.friend]);
			friendsRefreshKey += 1;
		} catch (error) {
			profileError = error instanceof Error ? error.message : m.contacts_error_add_failed();
		} finally {
			isAddingFriend = false;
		}
	}

	function closeProfilePreview() {
		profilePreview = null;
		profileError = '';
	}

	function messageProfilePreview() {
		if (!profilePreview) return;
		handleDirectMessage(profilePreview.id);
		closeProfilePreview();
	}

	function handleWindowKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') closeProfilePreview();
	}

	// Functions to handle chat actions
	function sendMessage(text: string) {
		chatStore.sendMessage(text, replyTo?.id);
		replyTo = null;
	}

	// Function to handle reacting to a message
	function reactToMessage(message: ChatMessage, emoji: string, existingReplyId?: string) {
		if (existingReplyId) {
			// Si l'utilisateur a déjà mis ce même émoji, on retire la réaction
			// (à brancher sur la méthode de suppression de chatStore / Protobuf)
			chatStore.deleteMessage?.(existingReplyId);
			return;
		}
		chatStore.sendMessage(emoji, message.id);
	}

	// Function to add an emoji to the input message
	function addEmoji(emoji: string) {
		inputMessage += emoji;
		closeEmojiPicker();
	}

	// Function to close the emoji picker
	function closeEmojiPicker() {
		isEmojiPickerOpen = false;
		emojiSearchQuery = ''; // remettre la recherche d'emoji à une chaîne vide lorsque le picker est fermé
	}

	// Function to toggle the emoji picker
	function toggleEmojiPicker() {
		isEmojiPickerOpen = !isEmojiPickerOpen;
		emojiSearchQuery = '';
	}

	function handleBackToGlobal() {
		if (variant === 'watch-room' && groupChannelId) {
			chatStore.joinChannel(groupChannelId);
		} else {
			chatStore.switchToGlobalChat();
		}
		onBackToGlobalChat?.();
	}

	function handleDirectMessage(userId: string) {
		chatStore.startDM(userId);
		onDirectMessage?.(userId);
	}

	async function inviteFriendToRoom(friend: Friend) {
		if (variant !== 'watch-room' || !groupChannelId || !roomInviteUrl) {
			throw new Error('Watch Room invitation is unavailable.');
		}
		chatStore.sendDirectMessage(
			friend.id,
			m.chat_watchroom_invite_message({ url: roomInviteUrl })
		);
	}

	// Effect for directMessageContact prop changes
	$effect(() => {
		if (directMessageContact && isInitialized) {
			chatStore.startDM(directMessageContact);
		} else if (
			!directMessageContact &&
			isInitialized &&
			isDM &&
			variant !== 'watch-room'
		) {
			chatStore.switchToGlobalChat();
		}
	});

	$effect(() => {
		if (
			variant === 'watch-room' &&
			!directMessageContact &&
			groupChannelId &&
			isInitialized &&
			isConnected &&
			joinedWatchChannelId !== groupChannelId
		) {
			chatStore.joinChannel(groupChannelId);
			joinedWatchChannelId = groupChannelId;
		}
	});

	onMount(() => {
		chatStore.retain();
		initChat();
	});

	onDestroy(() => {
		chatStore.release();
	});
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<!-- cette partie du code est le template HTML du composant Chat.svelte.
 Il utilise des directives Svelte pour lier les données et gérer les événements. 
 Le template est structuré en deux parties principales : la section de conversation et la barre latérale des contacts.
 La section de conversation contient l'en-tête du chat, la liste des messages et le composeur de messages. 
La barre latérale des contacts affiche les utilisateurs connus et permet de démarrer des conversations directes. */ -->

<div
	class="chat-container"
	class:connected={isConnected}
	class:watch-room={variant === 'watch-room'}
>
	<section class="conversation" aria-label={m.chat_conversation_label()}>
		<div class="chat-header">
			<span class="status-dot" class:connected={isConnected}></span>
			{#if isDM}
				<button
					class="back-button"
					type="button"
					onclick={handleBackToGlobal}
					aria-label={
						variant === 'watch-room'
							? m.chat_back_to_watchroom_label()
							: m.chat_back_to_global_label()
					}
				>
					←
				</button>
			{/if}
			<h3>{currentChannelName}</h3>
		</div>
		{#if chatStore.connectionError}
			<p class="chat-error" role="status">{chatStore.connectionError}</p>
		{/if}

		<MessageList
			{messages}
			currentUserId={myUserId}
			isDirectMessage={isDM}
			channelName={currentChannelName}
			onReply={(message: ChatMessage) => startReply(message)}
			onReact={reactToMessage}
			onOpenProfile={openProfile}
		/>

		<MessageComposer
			bind:inputMessage
			bind:isEmojiPickerOpen
			bind:emojiSearchQuery
			{isConnected}
			isDirectMessage={isDM}
			channelName={currentChannelName}
			onSendMessage={sendMessage}
			onToggleEmojiPicker={toggleEmojiPicker}
			onCloseEmojiPicker={closeEmojiPicker}
			onEmojiSelect={addEmoji}
		/>
	</section>

	<ContactsSidebar
		embedded
		onDirectMessage={handleDirectMessage}
		onInviteToRoom={inviteFriendToRoom}
		onFriendsChange={updateFriends}
		refreshKey={friendsRefreshKey}
		allowRoomInvites={variant === 'watch-room' && !!groupChannelId && !!roomInviteUrl}
	/>
</div>

{#if profileLoading || profilePreview || profileError}
	<div class="profile-overlay">
		<div class="profile-preview" role="dialog" aria-modal="true" aria-label={m.chat_profile_preview_title()}>
			<button
				class="profile-close"
				type="button"
				aria-label={m.chat_profile_close()}
				onclick={closeProfilePreview}
			>×</button>
			{#if profileLoading}
				<p class="profile-feedback" role="status">{m.chat_profile_loading()}</p>
			{:else if profilePreview}
				<div class="preview-banner">
					{#if profilePreview.bannerUrl}
						<img src={profilePreview.bannerUrl} alt="" />
					{/if}
				</div>
				<div class="preview-content">
					{#if profilePreview.avatarUrl}
						<img class="preview-avatar" src={profilePreview.avatarUrl} alt={profilePreview.displayName} />
					{:else}
						<div class="preview-avatar preview-avatar-fallback" aria-hidden="true">
							{profilePreview.displayName.slice(0, 1).toUpperCase()}
						</div>
					{/if}
					<h2>{profilePreview.displayName}</h2>
					<p class="preview-username">@{profilePreview.username}</p>
					{#if profilePreview.bio}
						<p class="preview-bio">{profilePreview.bio}</p>
					{/if}
					{#if profileError}
						<p class="profile-feedback preview-error" role="alert">{profileError}</p>
					{/if}
					{#if !isPreviewSelf}
						<div class="preview-actions">
							{#if isPreviewFriend}
								<button type="button" onclick={messageProfilePreview}>
									{m.chat_profile_message_button()}
								</button>
							{:else}
								<button
									type="button"
									disabled={isAddingFriend || !profilePreview.username}
									onclick={addPreviewFriend}
								>
									{isAddingFriend ? m.chat_profile_adding_friend() : m.chat_profile_add_friend()}
								</button>
							{/if}
						</div>
					{/if}
				</div>
			{:else if profileError}
				<p class="profile-feedback" role="alert">{profileError}</p>
			{/if}
		</div>
	</div>
{/if}

<style>
    .chat-container {
        position: relative;
        width: 100%;
        max-width: none;
        display: flex;
        flex-direction: row;
        overflow: hidden;
    }

    .conversation {
        display: flex;
        flex: 1;
        flex-direction: column;
        min-width: 0;
        height: 100%;
    }

    .chat-header {
        padding: 1rem;
        display: flex;
        align-items: center;
        gap: 0.75rem;
    }

    .status-dot {
        width: 10px;
        height: 10px;
        border-radius: 50%;
        transition: background-color 0.2s;
    }

    .chat-header h3 {
        margin: 0;
        font-size: 1rem;
    }

    .chat-error {
        margin: 0 1rem 0.5rem;
        color: #fca5a5;
        font-size: 0.8rem;
    }

    .back-button {
        border: 0;
        padding: 0;
        background: transparent;
        font-size: 1.25rem;
        cursor: pointer;
        line-height: 1;
    }

    .profile-overlay {
        position: fixed;
        inset: 0;
        z-index: 1000;
        display: grid;
        place-items: center;
        padding: 1rem;
        background: rgb(0 0 0 / 65%);
    }

    .profile-preview {
        position: relative;
        width: min(100%, 360px);
        overflow: hidden;
        border: 1px solid #3f3f46;
        border-radius: 12px;
        background: #18181b;
        color: #fff;
        box-shadow: 0 16px 48px rgb(0 0 0 / 55%);
    }

    .profile-close {
        position: absolute;
        top: 0.5rem;
        right: 0.5rem;
        z-index: 1;
        width: 2rem;
        height: 2rem;
        border: 1px solid rgb(255 255 255 / 25%);
        border-radius: 50%;
        background: rgb(24 24 27 / 80%);
        color: #fff;
        font-size: 1.25rem;
        cursor: pointer;
    }

    .preview-banner {
        height: 100px;
        background: linear-gradient(135deg, #8f015f, #27272a);
    }

    .preview-banner img {
        width: 100%;
        height: 100%;
        object-fit: cover;
    }

    .preview-content {
        padding: 0 1.25rem 1.25rem;
    }

    .preview-avatar {
        width: 64px;
        height: 64px;
        margin-top: -32px;
        border: 3px solid #18181b;
        border-radius: 16px;
        background: #27272a;
        object-fit: cover;
    }

    .preview-avatar-fallback {
        display: grid;
        place-items: center;
        color: #fff;
        font-size: 1.5rem;
        font-weight: 700;
    }

    .preview-content h2 {
        margin: 0.5rem 0 0;
        font-size: 1.1rem;
    }

    .preview-username,
    .preview-bio {
        margin: 0.25rem 0 0;
        color: #a1a1aa;
        font-size: 0.8rem;
    }

    .preview-bio {
        margin-top: 0.75rem;
        color: #e4e4e7;
        white-space: pre-wrap;
    }

    .preview-actions {
        margin-top: 1rem;
    }

    .preview-actions button {
        width: 100%;
        padding: 0.6rem 0.75rem;
        border: 1px solid #a855f7;
        border-radius: 6px;
        background: #581c87;
        color: #fff;
        font-weight: 600;
        cursor: pointer;
    }

    .preview-actions button:disabled {
        opacity: 0.6;
        cursor: not-allowed;
    }

    .profile-feedback {
        margin: 0;
        padding: 2.5rem 1.25rem;
        color: #e4e4e7;
        font-size: 0.9rem;
        text-align: center;
    }

    .preview-error {
        padding: 0.75rem 0 0;
        color: #fca5a5;
        text-align: left;
    }

    @media (max-width: 520px) {
        .chat-container {
            flex-direction: column;
        }

        .conversation {
            min-height: 300px;
        }
    }
</style>
