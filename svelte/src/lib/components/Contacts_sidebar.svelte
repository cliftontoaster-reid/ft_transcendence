<script lang="ts">
  import ContactActivity from '$lib/components/ContactActivity.svelte';
  import * as m from '$lib/paraglide/messages.js';

  interface User {
    id: string;
    name: string;
  }

  let {
    idPrefix,
    onDirectMessage,
    onRemoveContact,
    embedded = false,
    knownUsers = []
  }: {
    idPrefix: string;
    onDirectMessage?: (userId: string) => void;
    onRemoveContact?: (userId: string) => void;
    embedded?: boolean;
    knownUsers?: User[];
  } = $props();

  let contacts = $state<{ id: string; name: string; initials: string; online: boolean }[]>([
    { id: 'julien', name: 'Julien', initials: 'J', online: true },
    { id: 'leo', name: 'Léo', initials: 'L', online: true },
    { id: 'bastien', name: 'Bastien', initials: 'B', online: false },
  ]);

  let removedIds = $state<string[]>([]);

  $effect(() => {
    if (knownUsers.length > 0) {
      contacts = knownUsers
        .filter((user) => !removedIds.includes(user.id))
        .map((user) => ({
          id: user.id,
          name: user.name,
          initials: user.name.charAt(0).toUpperCase(),
          online: true,
        }));
    }
  });

  const ACTION_DM = 'dm';
  const ACTION_INVITE = 'invite';
  const ACTION_ACTIVITY = 'activity';
  const ACTION_REMOVE = 'remove';
  const actions = [ACTION_DM, ACTION_INVITE, ACTION_ACTIVITY, ACTION_REMOVE] as const;

  let pendingRemoveId = $state<string | null>(null);
  let activeContact = $state<string | null>(null);
  let selectedAction = $state('');
  let activityContact = $state<{ id: string; name: string; initials: string; online: boolean } | null>(null);
  let contactFilter = $state('all');
  let isAddContactOpen = $state(false);
  let newContactName = $state('');
  let addContactError = $state('');

  let visibleContacts = $derived(
    contacts.filter((contact) => {
      if (contactFilter === 'online') return contact.online;
      if (contactFilter === 'chats') return true;
      return true;
    }),
  );

  function toggleContact(id: string) {
    activeContact = activeContact === id ? null : id;
    selectedAction = '';
    pendingRemoveId = null;
  }

  function actionLabel(action: (typeof actions)[number], contactId?: string) {
    if (action === ACTION_DM) return m.contacts_action_send_dm();
    if (action === ACTION_INVITE) return m.contacts_action_invite_room();
    if (action === ACTION_ACTIVITY) return m.contacts_action_view_activity();
    return pendingRemoveId === contactId
      ? m.contacts_action_confirm_remove()
      : m.contacts_action_remove();
  }

  function chooseAction(action: (typeof actions)[number], contactId: string) {
    const contact = contacts.find((item) => item.id === contactId);

    if (action === ACTION_DM) {
      onDirectMessage?.(contactId);
      selectedAction = '';
      activeContact = null;
      pendingRemoveId = null;
    } else if (action === ACTION_ACTIVITY) {
      activityContact = contact ?? null;
      selectedAction = '';
      activeContact = null;
      pendingRemoveId = null;
    } else if (action === ACTION_REMOVE) {
      if (pendingRemoveId !== contactId) {
        pendingRemoveId = contactId;
        return;
      }

      removedIds = [...removedIds, contactId];
      contacts = contacts.filter((item) => item.id !== contactId);

      if (activityContact?.id === contactId) {
        activityContact = null;
      }

      selectedAction = m.contacts_removed_notice({ name: contact?.name ?? contactId });
      pendingRemoveId = null;
      activeContact = null;
      onRemoveContact?.(contactId);
    } else {
      selectedAction = m.contacts_action_coming_soon({
        action: actionLabel(action, contactId),
        name: contact?.name ?? contactId
      });
      activeContact = null;
      pendingRemoveId = null;
    }
  }

  function addContact(event: SubmitEvent) {
    event.preventDefault();
    const name = newContactName.trim();
    if (!name) {
      addContactError = m.contacts_error_enter_name();
      return;
    }
    if (contacts.some((contact) => contact.name.toLowerCase() === name.toLowerCase())) {
      addContactError = m.contacts_error_duplicate();
      return;
    }

    const id = name.toLowerCase().replace(/\s+/g, '-');
    removedIds = removedIds.filter((removedId) => removedId !== id);
    contacts.push({ id, name, initials: name.charAt(0).toUpperCase(), online: false });
    newContactName = '';
    addContactError = '';
    isAddContactOpen = false;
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

{#if activityContact}
  <ContactActivity contact={activityContact} onClose={() => (activityContact = null)} />
{/if}

<aside class="contacts-sidebar" class:embedded>
  <section class="contacts-panel" aria-label={m.contacts_panel_label()}>
    <div class="contacts-heading">
      <h2>{m.contacts_title()}</h2>
      <div class="contact-toolbar">
        <label class="contact-filter-label">
          <span class="visually-hidden">{m.contacts_filter_label()}</span>
          <select
            id={`${idPrefix}-contacts-filter`}
            name={`${idPrefix}-contacts-filter`}
            bind:value={contactFilter}
            aria-label={m.contacts_filter_label()}
          >
            <option value="all">{m.contacts_filter_all()}</option>
            <option value="online">{m.contacts_filter_online()}</option>
            <option value="chats">{m.contacts_filter_in_chats()}</option>
          </select>
        </label>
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
    {#if isAddContactOpen}
      <form class="add-contact-form" onsubmit={addContact}>
        <label class="visually-hidden" for="new-contact-name">{m.contacts_contact_name_label()}</label>
        <input
          id={`${idPrefix}-new-contact-name`}
          name={`${idPrefix}-new-contact-name`}
          bind:value={newContactName}
          placeholder={m.contacts_contact_name_placeholder()}
          autocomplete="off"
        />
        <button type="submit">{m.contacts_add_label_short()}</button>
        {#if addContactError}
          <p class="add-contact-error" role="alert">{addContactError}</p>
        {/if}
      </form>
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
            <span class="contact-avatar">{contact.initials}</span>
            <span class="contact-name">{contact.name}</span>
            <span
              class:offline={!contact.online}
              class="contact-status"
              aria-label={contact.online ? m.contacts_status_online() : m.contacts_status_offline()}
            ></span>
          </button>
          {#if activeContact === contact.id}
            <div class="contact-actions" role="menu" aria-label={m.contacts_actions_menu_label({ name: contact.name })}>
              {#each actions as action (action)}
                <button
                  class="contact-action"
                  class:danger={action === ACTION_REMOVE}
                  type="button"
                  role="menuitem"
                  onclick={() => chooseAction(action, contact.id)}
                >
                  {actionLabel(action, contact.id)}
                </button>
              {/each}
            </div>
          {/if}
        </li>
      {/each}
    </ul>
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

  .contact-filter-label {
    flex: 1;
    min-width: 0;
  }

  .contact-filter-label select {
    width: 100%;
    box-sizing: border-box;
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

  .add-contact-error {
    grid-column: 1 / -1;
    margin: 0;
    color: #fca5a5;
    font-size: 0.65rem;
  }

  .contact-filter-label select {
    height: 22px;
    padding: 0 0.25rem;
    border: 1px solid rgb(255 173 92 / 65%);
    border-radius: 4px;
    background: #35242b;
    color: #ffad5c;
    font-size: 0.65rem;
    text-align: center;
    text-align-last: center;
    cursor: pointer;
    transition:
      background-color 0.2s ease,
      box-shadow 0.2s ease,
      border-color 0.2s ease;
  }

  .contact-filter-label select:hover,
  .contact-filter-label select:focus-visible {
    border-color: #ffad5c;
    background: #472b28;
    box-shadow: 0 0 6px rgb(255 122 26 / 55%);
  }

  .contact-filter-label select:focus-visible {
    outline: 2px solid #ffad5c;
    outline-offset: 2px;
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

  .contact-avatar {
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

  .contact-name {
    overflow: hidden;
    font-size: 0.8rem;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .contact-status {
    flex: 0 0 7px;
    width: 7px;
    height: 7px;
    margin-left: auto;
    border-radius: 50%;
    background: #22c55e;
  }

  .contact-status.offline {
    background: #71717a;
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

  @media (max-width: 767px) {
    .contacts-panel {
      padding: 0.75rem 1rem 1.25rem;
    }

    .contacts-heading {
      gap: 0.6rem;
      margin-bottom: 0.75rem;
    }

    .contact-toolbar > * {
      flex: 1 1 0;
      min-width: 0;
    }

    .add-contact-button {
      height: 34px;
      padding: 0 0.5rem;
      font-size: 0.75rem;
    }

    .contact-filter-label select {
      height: 34px;
      font-size: 0.75rem;
    }

    .contact-list {
      display: flex;
      gap: 0.75rem;
      overflow-x: auto;
      overflow-y: hidden;
      padding-bottom: 0.25rem;
      overscroll-behavior-x: contain;
      scrollbar-width: thin;
    }

    .contact-item {
      flex: 0 0 min(180px, 42vw);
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