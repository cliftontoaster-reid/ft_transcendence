<script lang="ts">
  import type { Pathname } from '$app/types';
  import { localizeHref } from '$lib/paraglide/runtime.js';
  import { chatStore } from '$lib/chat/store.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface Friend {
    id: string;
    username: string;
    displayName: string;
  }

  let {
    onDirectMessage,
    onInviteToRoom,
    onFriendsChange,
    refreshKey = 0,
    embedded = false,
    allowRoomInvites = false
  }: {
    onDirectMessage?: (userId: string) => void;
    onInviteToRoom?: (friend: Friend) => Promise<void>;
    onFriendsChange?: (friends: Friend[], outgoingRequestIds?: string[]) => void;
    refreshKey?: number;
    embedded?: boolean;
    allowRoomInvites?: boolean;
  } = $props();

  let friends = $state<Friend[]>([]);
  let incomingRequests = $state<Friend[]>([]);
  let outgoingRequests = $state<Friend[]>([]);
  let respondingToRequestId = $state<string | null>(null);
  let contacts = $derived(friends.map((friend) => ({
    ...friend,
    name: friend.displayName || friend.username,
    initials: (friend.displayName || friend.username).charAt(0).toUpperCase(),
    isOnline: !!chatStore.onlineUsers[friend.id.replaceAll('-', '').toLowerCase()],
    hasUnreadDM: !!chatStore.unreadDirectMessages[friend.id.replaceAll('-', '').toLowerCase()],
    online: false
  })));

  const ACTION_DM = 'dm';
  const ACTION_INVITE = 'invite';
  const ACTION_PROFILE = 'profile';
  const ACTION_REMOVE = 'remove';
  const actions = $derived(
    allowRoomInvites
      ? [ACTION_DM, ACTION_INVITE, ACTION_PROFILE, ACTION_REMOVE]
      : [ACTION_DM, ACTION_PROFILE, ACTION_REMOVE]
  );

  let pendingRemoveId = $state<string | null>(null);
  let activeContact = $state<string | null>(null);
  let selectedAction = $state('');
  let isAddContactOpen = $state(false);
  let newContactUsername = $state('');
  let addContactError = $state('');
  let loadError = $state('');
  let isLoading = $state(true);

  const visibleContacts = $derived(contacts);

  function profileHref(username: string) {
    return localizeHref(`/profile/${encodeURIComponent(username)}` as Pathname);
  }

  $effect(() => {
    refreshKey;
    void loadFriends();
  });

  async function loadFriends() {
    isLoading = true;
    try {
      const response = await fetch('/api/friends');
      const body = (await response.json().catch(() => null)) as
        | {
            friends?: Friend[];
            incomingRequests?: Friend[];
            outgoingRequests?: Friend[];
          }
        | null;
      if (!response.ok || !body || !Array.isArray(body.friends)) {
        throw new Error('Unable to load friends');
      }
      friends = body.friends;
      incomingRequests = body.incomingRequests ?? [];
      outgoingRequests = body.outgoingRequests ?? [];
      onFriendsChange?.(body.friends, outgoingRequests.map((request) => request.id));
      loadError = '';
    } catch (error) {
      console.error('Failed to load friends', error);
      loadError = m.contacts_error_load_failed();
    } finally {
      isLoading = false;
    }
  }

  function toggleContact(id: string) {
    activeContact = activeContact === id ? null : id;
    selectedAction = '';
    pendingRemoveId = null;
  }

  function actionLabel(action: (typeof actions)[number], contactId?: string) {
    if (action === ACTION_DM) return m.contacts_action_send_dm();
    if (action === ACTION_INVITE) return m.contacts_action_invite_room();
    if (action === ACTION_PROFILE) return m.nav_profile();
    return pendingRemoveId === contactId
      ? m.contacts_action_confirm_remove()
      : m.contacts_action_remove();
  }

  async function chooseAction(action: (typeof actions)[number], contactId: string) {
    const contact = contacts.find((item) => item.id === contactId);

    if (action === ACTION_DM) {
      onDirectMessage?.(contactId);
      selectedAction = '';
      activeContact = null;
      pendingRemoveId = null;
    } else if (action === ACTION_INVITE) {
      if (!contact || !onInviteToRoom) return;
      try {
        await onInviteToRoom(contact);
        selectedAction = m.contacts_room_invite_sent({ name: contact.name });
      } catch (error) {
        console.error('Failed to invite friend to watch room', error);
        selectedAction = m.contacts_room_invite_failed();
      }
      activeContact = null;
      pendingRemoveId = null;
    } else if (action === ACTION_PROFILE) {
      activeContact = null;
      pendingRemoveId = null;
    } else if (action === ACTION_REMOVE) {
      if (pendingRemoveId !== contactId) {
        pendingRemoveId = contactId;
        return;
      }

      try {
        const response = await fetch('/api/friends', {
          method: 'DELETE',
          headers: { 'Content-Type': 'application/json' },
          body: JSON.stringify({ friendId: contactId })
        });
        if (!response.ok) throw new Error('Unable to remove friend');
        friends = friends.filter((friend) => friend.id !== contactId);
        onFriendsChange?.(friends, outgoingRequests.map((request) => request.id));
        selectedAction = m.contacts_removed_notice({ name: contact?.name ?? contactId });
      } catch (error) {
        console.error('Failed to remove friend', error);
        selectedAction = m.contacts_error_remove_failed();
      }
      pendingRemoveId = null;
      activeContact = null;
    } else {
      selectedAction = m.contacts_action_coming_soon({
        action: actionLabel(action, contactId),
        name: contact?.name ?? contactId
      });
      activeContact = null;
      pendingRemoveId = null;
    }
  }

  async function addContact(event: SubmitEvent) {
    event.preventDefault();
    const username = newContactUsername.trim().replace(/^@/, '');
    if (!username) {
      addContactError = m.contacts_error_enter_name();
      return;
    }
    if (friends.some((friend) => friend.username.toLowerCase() === username.toLowerCase())) {
      addContactError = m.contacts_error_duplicate();
      return;
    }
    if (outgoingRequests.some((request) => request.username.toLowerCase() === username.toLowerCase())) {
      addContactError = m.contacts_request_already_sent();
      return;
    }

    try {
      const response = await fetch('/api/friends', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ username })
      });
      const body = (await response.json().catch(() => null)) as
        | { friend?: Friend }
        | null;
      if (response.status === 404) {
        addContactError = m.contacts_error_user_not_found();
        return;
      }
      if (!response.ok || !body?.friend) throw new Error('Unable to add friend');
      const friend = body.friend;
      if (!outgoingRequests.some((request) => request.id === friend.id)) {
        outgoingRequests = [...outgoingRequests, friend];
      }
      onFriendsChange?.(friends, outgoingRequests.map((request) => request.id));
      selectedAction = m.contacts_request_sent_notice({
        name: friend.displayName || friend.username
      });
      newContactUsername = '';
      addContactError = '';
      isAddContactOpen = false;
    } catch (error) {
      console.error('Failed to add friend', error);
      addContactError = m.contacts_error_add_failed();
    }
  }

  async function respondToRequest(request: Friend, accept: boolean) {
    if (respondingToRequestId) return;
    respondingToRequestId = request.id;
    try {
      const response = await fetch('/api/friends/requests', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ requesterId: request.id, accept })
      });
      if (!response.ok) throw new Error('Unable to respond to friend request');

      incomingRequests = incomingRequests.filter((item) => item.id !== request.id);
      if (accept) {
        outgoingRequests = outgoingRequests.filter((item) => item.id !== request.id);
        outgoingRequests = outgoingRequests.filter((item) => item.id !== request.id);
        friends = [...friends, request];
        selectedAction = m.contacts_request_accepted_notice({
          name: request.displayName || request.username
        });
      } else {
        selectedAction = m.contacts_request_declined_notice({
          name: request.displayName || request.username
        });
      }
      onFriendsChange?.(friends, outgoingRequests.map((item) => item.id));
    } catch (error) {
      console.error('Failed to respond to friend request', error);
      selectedAction = m.contacts_error_respond_request();
    } finally {
      respondingToRequestId = null;
    }
  }

  function handleWindowKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      activeContact = null;
      pendingRemoveId = null;
      isAddContactOpen = false;
    }
  }

  function handleWindowClick(event: MouseEvent) {
    if (!(event.target instanceof Element)) return;
    if (event.target.closest('.contact, .contact-actions')) return;

    activeContact = null;
    pendingRemoveId = null;
  }
</script>

<svelte:window onkeydown={handleWindowKeydown} onclick={handleWindowClick} />

<aside class="contacts-sidebar" class:embedded class:has-active-contact={activeContact !== null}>
  <section class="contacts-panel" aria-label={m.contacts_panel_label()}>
    <div class="contacts-heading">
      <h2>{m.contacts_title()}</h2>
      <div class="contact-toolbar">
        <button
          class="add-contact-button"
          type="button"
          aria-label={m.contacts_add_label()}
          aria-expanded={isAddContactOpen}
          onclick={() => {
            isAddContactOpen = !isAddContactOpen;
            addContactError = '';
          }}
        >
          <span aria-hidden="true">+</span>
          <span>{m.contacts_add_label_short()}</span>
        </button>
      </div>
    </div>
    {#if loadError}
      <p class="add-contact-error" role="alert">{loadError}</p>
    {/if}
    {#if isAddContactOpen}
      <form class="add-contact-form" onsubmit={addContact}>
        <label class="visually-hidden" for="new-contact-username">{m.contacts_contact_name_label()}</label>
        <input
          id="new-contact-username"
          bind:value={newContactUsername}
          placeholder={m.contacts_contact_name_placeholder()}
          autocomplete="username"
        />
        <button type="submit">{m.contacts_add_label_short()}</button>
        {#if addContactError}
          <p class="add-contact-error" role="alert">{addContactError}</p>
        {/if}
      </form>
    {/if}
    {#if incomingRequests.length > 0}
      <section class="friend-requests" aria-label={m.contacts_incoming_requests()}>
        <h3>{m.contacts_incoming_requests()}</h3>
        <ul class="request-list">
          {#each incomingRequests as request (request.id)}
            <li class="request-item">
              <span>{request.displayName || request.username}</span>
              <div class="request-actions">
                <button
                  type="button"
                  disabled={respondingToRequestId === request.id}
                  onclick={() => respondToRequest(request, true)}
                >
                  {m.contacts_request_accept()}
                </button>
                <button
                  type="button"
                  class="decline"
                  disabled={respondingToRequestId === request.id}
                  onclick={() => respondToRequest(request, false)}
                >
                  {m.contacts_request_decline()}
                </button>
              </div>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    {#if outgoingRequests.length > 0}
      <section class="friend-requests" aria-label={m.contacts_outgoing_requests()}>
        <h3>{m.contacts_outgoing_requests()}</h3>
        <ul class="request-list">
          {#each outgoingRequests as request (request.id)}
            <li class="request-item">
              <span>{request.displayName || request.username}</span>
              <span class="request-pending">{m.contacts_request_pending()}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}
    <ul class="contact-list">
      {#each visibleContacts as contact (contact.id)}
        <li class="contact-item">
          <button
            class="contact"
            type="button"
            aria-haspopup="menu"
            aria-expanded={activeContact === contact.id}
            onclick={() => toggleContact(contact.id)}
          >
            <span class="contact-avatar">
              {contact.initials}
              {#if contact.isOnline}
                <span class="online-dot" aria-hidden="true"></span>
                <span class="visually-hidden">{m.contacts_status_online()}</span>
              {/if}
            </span>
            <span class="contact-name">{contact.name}</span>
            {#if contact.hasUnreadDM}
              <span class="unread-dot" aria-hidden="true"></span>
              <span class="visually-hidden">{m.contacts_unread_dm()}</span>
            {/if}
          </button>
          {#if activeContact === contact.id}
            <div class="contact-actions" role="menu" aria-label={m.contacts_actions_menu_label({ name: contact.name })}>
              {#each actions as action (action)}
                {#if action === ACTION_PROFILE}
                  <a
                    class="contact-action"
                    href={profileHref(contact.username)}
                    role="menuitem"
                    onclick={() => (activeContact = null)}
                  >{actionLabel(action, contact.id)}</a>
                {:else}
                  <button
                    class="contact-action"
                    class:danger={action === ACTION_REMOVE}
                    type="button"
                    role="menuitem"
                    onclick={() => chooseAction(action, contact.id)}
                  >
                    {actionLabel(action, contact.id)}
                  </button>
                {/if}
              {/each}
            </div>
          {/if}
        </li>
      {/each}
    </ul>
    {#if !isLoading && !loadError && visibleContacts.length === 0}
      <p class="empty-contacts">{m.contacts_empty()}</p>
    {/if}
    <p class="action-notice" aria-live="polite">{selectedAction}</p>
  </section>
</aside>


<style>
  .contacts-sidebar {
    width: calc(100% + max(1.5rem, calc((100vw - 1600px) / 2 + 1.5rem)));
    margin-right: calc(-1 * max(1.5rem, calc((100vw - 1600px) / 2 + 1.5rem)));
    height: 100%;
    box-sizing: border-box;
  }

  .contacts-sidebar.embedded {
    width: 140px;
    min-width: 140px;
    margin: 0;
    height: 100%;
  }

  .contacts-panel {
    height: 100%;
    padding: 0.9rem 0.75rem;
    background: #18181b;
    color: #fff;
    border-radius: 6px;
    box-sizing: border-box;
    box-shadow:
      0 8px 24px rgba(0, 0, 0, 0.4),
      0 0 8px 1px rgb(255 122 26 / 18%),
      0 0 16px 3px rgb(255 122 26 / 8%);
    transition: box-shadow 0.25s ease;
  }

  .embedded .contacts-panel {
    height: 100%;
    background: rgb(24 24 27 / 75%);
    border-radius: 0;
    border-left: 1px solid #27272a;
    box-shadow: none;
  }

  .embedded .contacts-panel:hover,
  .embedded .contacts-panel:focus-within {
    box-shadow: none;
  }

  .contacts-panel:hover,
  .contacts-panel:focus-within {
    box-shadow:
      0 8px 24px rgba(0, 0, 0, 0.4),
      0 0 8px 2px rgb(255 122 26 / 65%),
      0 0 24px 6px rgb(255 122 26 / 30%);
  }

  .contacts-panel h2 {
    margin: 0;
    color: #ffad5c;
    font-size: 0.9rem;
  }

  .contacts-heading {
    display: grid;
    justify-items: start;
    gap: 0.4rem;
    margin-bottom: 0.75rem;
  }

  .contact-toolbar {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    width: 100%;
  }

  .add-contact-button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 0.2rem;
    flex: 1;
    min-width: 0;
    width: 100%;
    height: 22px;
    padding: 0 0.25rem;
    border: 1px solid rgb(255 173 92 / 65%);
    border-radius: 4px;
    background: #35242b;
    color: #ffad5c;
    font-size: 0.65rem;
    line-height: 1;
    box-sizing: border-box;
    cursor: pointer;
    text-decoration: none;
    transition:
      background-color 0.2s ease,
      box-shadow 0.2s ease,
      border-color 0.2s ease;
  }

  .add-contact-button:hover,
  .add-contact-button:focus-visible {
    border-color: #ffad5c;
    background: #472b28;
    box-shadow: 0 0 6px rgb(255 122 26 / 55%);
  }

  .add-contact-button:focus-visible,
  .add-contact-form input:focus-visible,
  .add-contact-form button:focus-visible {
    outline: 2px solid #ffad5c;
    outline-offset: 2px;
  }

  .add-contact-form {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    gap: 0.4rem;
    margin-bottom: 0.75rem;
  }

  .add-contact-form input {
    min-width: 0;
    padding: 0.35rem;
    border: 1px solid #3f3f46;
    border-radius: 4px;
    background: #202024;
    color: #fff;
    font-size: 0.7rem;
  }

  .add-contact-form button {
    padding: 0 0.45rem;
    border: 1px solid rgb(255 173 92 / 65%);
    border-radius: 4px;
    background: #35242b;
    color: #ffad5c;
    font-size: 0.7rem;
    cursor: pointer;
  }

  .add-contact-form button:hover {
    background: #472b28;
  }

  .friend-requests {
    margin-bottom: 0.75rem;
  }

  .friend-requests h3 {
    margin: 0 0 0.35rem;
    color: #ffad5c;
    font-size: 0.7rem;
  }

  .request-list {
    display: grid;
    gap: 0.35rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .request-item {
    display: grid;
    gap: 0.3rem;
    min-width: 0;
    color: #e4e4e7;
    font-size: 0.7rem;
  }

  .request-item > span:first-child {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .request-actions {
    display: flex;
    gap: 0.25rem;
  }

  .request-actions button {
    flex: 1;
    padding: 0.25rem;
    border: 1px solid rgb(255 173 92 / 65%);
    border-radius: 4px;
    background: #35242b;
    color: #ffad5c;
    font-size: 0.65rem;
    cursor: pointer;
  }

  .request-actions button.decline {
    border-color: #52525b;
    background: #27272a;
    color: #d4d4d8;
  }

  .request-pending {
    color: #a1a1aa;
    font-size: 0.65rem;
  }

  .add-contact-error {
    grid-column: 1 / -1;
    margin: 0;
    color: #fca5a5;
    font-size: 0.65rem;
  }

  .visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0, 0, 0, 0);
    white-space: nowrap;
    clip-path: inset(50%);
  }

  .contact-list {
    display: grid;
    gap: 0.7rem;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .contact-item {
    position: relative;
    min-width: 0;
  }

  .contact {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    min-width: 0;
    width: 100%;
    padding: 0;
    border: 0;
    background: transparent;
    color: inherit;
    text-align: left;
    cursor: pointer;
  }

  .contact:hover .contact-name,
  .contact:focus-visible .contact-name {
    color: #ffad5c;
  }

  .contact:focus-visible,
  .contact-action:focus-visible {
    outline: 2px solid #ffad5c;
    outline-offset: 2px;
  }

  .contact-actions {
    position: absolute;
    top: calc(100% + 0.35rem);
    right: 0;
    z-index: 2;
    display: grid;
    width: max-content;
    min-width: 190px;
    padding: 0.35rem;
    border: 1px solid #3f3f46;
    border-radius: 8px;
    background: #202024;
    box-shadow: 0 8px 24px rgb(0 0 0 / 40%);
  }

  .contact-action {
    padding: 0.6rem 0.7rem;
    border: 0;
    border-radius: 5px;
    background: transparent;
    color: #fff;
    text-align: left;
    font-size: 0.8rem;
    cursor: pointer;
  }

  .contact-action:hover {
    background: #35242b;
    color: #ffad5c;
  }

  .action-notice {
    min-height: 1em;
    margin: 0.8rem 0 0;
    color: #a1a1aa;
    font-size: 0.7rem;
  }

  .empty-contacts {
    margin: 0.75rem 0 0;
    color: #a1a1aa;
    font-size: 0.7rem;
  }

  .contact-avatar {
    position: relative;
    display: grid;
    flex: 0 0 30px;
    width: 30px;
    height: 30px;
    place-items: center;
    border-radius: 50%;
    background: #35242b;
    color: #ffad5c;
    font-size: 0.65rem;
    font-weight: 700;
  }

  .online-dot {
    position: absolute;
    right: -1px;
    bottom: -1px;
    width: 8px;
    height: 8px;
    border: 1.5px solid #18181b;
    border-radius: 50%;
    background: #22c55e;
    box-shadow: 0 0 6px rgb(34 197 94 / 70%);
  }

  .contact-name {
    overflow: hidden;
    font-size: 0.8rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .unread-dot {
    flex: 0 0 8px;
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: #ef4444;
    box-shadow: 0 0 7px rgb(239 68 68 / 70%);
  }

  .contact-action.danger {
    color: #fca5a5;
  }

  .contact-action.danger:hover {
    background: rgb(127 29 29 / 45%);
    color: #fecaca;
  }

  @media (max-width: 1000px) {
    .contacts-sidebar {
      width: 100%;
      margin-right: 0;
      height: auto;
    }

    .contacts-panel {
      height: auto;
    }

    .contacts-sidebar.embedded {
      width: 140px;
      min-width: 140px;
      height: 100%;
    }

    .embedded .contacts-panel {
      height: 100%;
    }
  }

  @media (max-width: 520px) {
    .contacts-panel {
      padding: 0.75rem 1rem;
    }

    .contact-list {
      display: grid;
      gap: 1rem;
      overflow-x: auto;
    }

    .contact-item {
      flex: 0 0 auto;
    }

    .contacts-sidebar.embedded {
      width: 100%;
      min-width: 0;
      height: auto;
    }

    .embedded .contacts-panel {
      height: auto;
      border-top: 1px solid #27272a;
      border-left: 0;
    }

    
  }
</style>