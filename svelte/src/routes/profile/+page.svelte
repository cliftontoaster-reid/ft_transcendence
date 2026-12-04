<script lang="ts">
    import { goto } from '$app/navigation';
    import { enhance } from '$app/forms';
    import { logout } from '$lib/auth';
    import ProfileCard from '$lib/components/ProfileCard.svelte';
    import { ageBrackets, ageLabels } from '$lib/profile';
    import * as m from '$lib/paraglide/messages.js';
    import type { ActionData, PageData } from './$types';

    let { data, form }: { data: PageData; form: ActionData } = $props();
    let loggingOut = $state(false);
    let logoutError = $state('');

    // Shape comes from `user.proto` (User) and the `users` table of db.dbml.
    const profile = $derived(data.profile);
    let editing = $derived(data.setupUsername);

    // Live username check against UserService.CheckUsernameAvailability. Purely a hint:
    // the server still rejects a taken username on submit.
    type UsernameStatus = 'idle' | 'checking' | 'available' | 'taken' | 'invalid';
    let usernameStatus = $state<UsernameStatus>('idle');
    let timer: ReturnType<typeof setTimeout> | undefined;
    let controller: AbortController | undefined;
    let bannerUrlInput = $state<HTMLInputElement>();
    let bannerFileInput = $state<HTMLInputElement>();

    function cancelUsernameCheck() {
        clearTimeout(timer);
        controller?.abort();
    }

    function checkUsername(event: Event) {
        const value = (event.currentTarget as HTMLInputElement).value.trim();
        cancelUsernameCheck();
        // empty, or unchanged: nothing to check (your own username is not "taken")
        if (!value || value === profile.username) {
            usernameStatus = 'idle';
            return;
        }
        usernameStatus = 'checking';
        timer = setTimeout(async () => {
            controller = new AbortController();
            try {
                const res = await fetch(
                    `/api/username-available?username=${encodeURIComponent(value)}`,
                    { signal: controller.signal }
                );
                if (res.status === 400) usernameStatus = 'invalid';
                else if (!res.ok) usernameStatus = 'idle';
                else usernameStatus = (await res.json()).available ? 'available' : 'taken';
            } catch (e) {
                if ((e as Error).name !== 'AbortError') usernameStatus = 'idle';
            }
        }, 400);
    }

    function toggleEditing() {
        editing = !editing;
        cancelUsernameCheck();
        usernameStatus = 'idle';
    }

    async function handleLogout() {
        loggingOut = true;
        logoutError = '';
        try {
            await logout();
        } catch (error) {
            console.error('Logout request failed', error);
            logoutError = m.profile_logout_error();
            loggingOut = false;
            return;
        }

        await goto('/login', { invalidateAll: true });
    }

    function onBannerUrlInput() {
        if (bannerUrlInput?.value.trim() && bannerFileInput) bannerFileInput.value = '';
    }

    function onBannerFileChange() {
        if (bannerFileInput?.files?.length && bannerUrlInput) bannerUrlInput.value = '';
    }

    $effect(() => cancelUsernameCheck);

    function usernameHint(status: UsernameStatus): string | undefined {
        if (status === 'checking') return m.profile_username_checking();
        if (status === 'available') return m.profile_username_available();
        if (status === 'taken') return m.profile_username_taken();
        if (status === 'invalid') return m.profile_username_invalid();
        return undefined;
    }
</script>

<svelte:head>
    <title>{profile.displayName} | {m.profile_page_title_suffix()}</title>
</svelte:head>

<ProfileCard {profile}>
    {#snippet actions()}
        <button class="primary" type="button" onclick={toggleEditing}>
            {editing ? m.profile_edit_cancel() : m.profile_edit_start()}
        </button>
    {/snippet}

    {#if editing}
        <form
            class="edit-form"
            method="POST"
            enctype="multipart/form-data"
            action="?/update"
            use:enhance={() =>
                async ({ result, update }) => {
                    await update({ reset: false });
                    if (result.type === 'success') editing = false;
                }}
        >
            {#if data.setupUsername}
                <input type="hidden" name="setup" value="username" />
                <p class="intro">Choose a username to finish setting up your account.</p>
            {/if}

            {#if form?.message}
                <p class="error" role="alert">{form.message}</p>
            {/if}

            <label>
                {m.profile_edit_display_name()}
                <input
                    name="display_name"
                    maxlength="256"
                    required={!data.setupUsername}
                    value={form?.values?.display_name ?? profile.displayName}
                />
            </label>
            <label>
                {m.profile_edit_username()}
                <input
                    name="username"
                    maxlength="64"
                    required={data.setupUsername}
                    value={form?.values?.username ?? profile.username}
                    oninput={checkUsername}
                />
                {#if usernameHint(usernameStatus)}
                    <span
                        class="hint"
                        class:error={usernameStatus === 'taken' || usernameStatus === 'invalid'}
                        class:ok={usernameStatus === 'available'}
                        aria-live="polite"
                    >
                        {usernameHint(usernameStatus)}
                    </span>
                {/if}
            </label>
            <label>
                {m.profile_edit_avatar_url()}
                <input
                    name="avatar_url"
                    maxlength="2048"
                    value={form?.values?.avatar_url ?? profile.avatarUrl}
                />
            </label>
            <label>
                Avatar image
                <input
                    name="avatar_file"
                    type="file"
                    accept="image/png,image/jpeg,image/gif,image/webp"
                />
                <span class="hint">PNG, JPEG, GIF or WebP (max 5 MB). A file replaces the URL.</span>
            </label>
            <label>
                Banner URL
                <input
                    name="banner_url"
                    maxlength="2048"
                    value={form?.values?.banner_url ?? profile.bannerUrl}
                    bind:this={bannerUrlInput}
                    oninput={onBannerUrlInput}
                />
            </label>
            <label>
                Banner image
                <input
                    name="banner_file"
                    type="file"
                    accept="image/png,image/jpeg,image/gif,image/webp"
                    bind:this={bannerFileInput}
                    onchange={onBannerFileChange}
                />
                <span class="hint">Choose either a URL or an image file, not both.</span>
            </label>
            <label>
                {m.profile_edit_bio()}
                <textarea name="bio" maxlength="500">{form?.values?.bio ?? profile.bio}</textarea>
            </label>
            <label>
                {m.profile_age_bracket_label()}
                <select name="age">
                    {#each ageBrackets as bracket (bracket)}
                        <option
                            value={bracket}
                            selected={bracket === (form?.values?.age ?? profile.age)}
                        >
                            {ageLabels[bracket]}
                        </option>
                    {/each}
                </select>
            </label>

            <div class="form-actions">
                <button class="primary" type="submit">{m.profile_edit_save()}</button>
            </div>
        </form>
    {/if}

    {#snippet footer()}
        <div class="logout-section">
            {#if logoutError}
                <p class="error" role="alert">{logoutError}</p>
            {/if}
            <button class="logout" type="button" onclick={handleLogout} disabled={loggingOut}>
                {m.profile_logout()}
            </button>
        </div>
    {/snippet}
</ProfileCard>

<style>
    * {
        box-sizing: border-box;
    }

    button {
        border: none;
        border-radius: 999px;
        padding: 0.9rem 1.4rem;
        font-weight: 700;
        cursor: pointer;
        transition: transform 0.15s ease;
    }

    button:hover {
        transform: translateY(-1px);
    }

    .primary {
        background: #ff8a1d;
        color: #120d09;
    }

    .logout {
        background: transparent;
        border: 1px solid rgba(255, 138, 29, 0.6);
        color: #ffb06b;
    }

    .logout-section {
        display: flex;
        flex-direction: column;
        align-items: flex-end;
        gap: 0.75rem;
    }

    @media (max-width: 760px) {
        button {
            width: 100%;
        }

        .logout-section {
            width: 100%;
        }
    }

    .edit-form {
        display: grid;
        gap: 14px;
        padding: 0 20px 20px;
        color: #fff;
    }

    .edit-form label {
        display: grid;
        gap: 6px;
        font-size: 0.85rem;
        opacity: 0.85;
    }

    .edit-form input,
    .edit-form textarea,
    .edit-form select {
        font: inherit;
        color: inherit;
        background: #111;
        border: 1px solid rgba(255, 138, 29, 0.25);
        border-radius: 10px;
        padding: 10px 12px;
    }

    .edit-form textarea {
        min-height: 96px;
        resize: vertical;
    }

    .form-actions {
        display: flex;
        gap: 10px;
    }

    .error {
        color: #ff6b6b;
        margin: 0;
    }

    .hint {
        font-size: 0.8rem;
        opacity: 0.85;
    }

    .hint.ok {
        color: #6bd68a;
    }
</style>
