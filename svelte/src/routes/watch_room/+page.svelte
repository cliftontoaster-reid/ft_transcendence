<script lang="ts">
  import Chat from '$lib/components/chat/Chat.svelte';
  import VideoPlayer from '$lib/components/videoPlayer/videoPlayer.svelte';
  import * as m from '$lib/paraglide/messages.js';
  import '$lib/components/chat/css/watch-room.scss';

  let { data }: { data: PageData } = $props();
  const film = $derived(data.film);

  function handleBack() {
    // Permet de retourner à la page précédente
    history.back();
  }
</script>

<svelte:head>
  <title>{film.title} - {m.watchroom_page_title_suffix()}</title>
</svelte:head>

<main class="watch-page">
  <!-- Bouton de retour en haut de page -->
  <button class="back-btn" onclick={handleBack}>
    ← {m.watchroom_back_to_catalog()}
  </button>

  <div class="watch-content">
    <div class="player-wrapper">
      <VideoPlayer
        src={film.src}
        poster={film.poster}
        title={film.title}
      />
    </div>

    <aside class="chat-sidebar" aria-label={m.watchroom_chat_sidebar_label()}>
      <Chat variant="watch-room" />
    </aside>
  </div>
</main>
