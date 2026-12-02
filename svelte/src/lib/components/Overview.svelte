<script>
  import * as m from '$lib/paraglide/messages.js';

  let { 
    title = m.overview_default_title(),
    description = m.overview_default_description(),
    imageUrl = 'https://picsum.photos/1280/720',
    primaryActionText = m.overview_default_primary_action(),
    secondaryActionText = m.overview_default_secondary_action(),
    playHref = '/watch_room',
    onPrimaryClick,
    onSecondaryClick
  } = $props();

	// Variable pour gérer l'ouverture de la modale "More infos"
	let isModalOpen = $state(false);
</script>

<div class="overview-container">
	<!-- Image de fond -->
	<img src={imageUrl} alt={title} class="overview-bg" loading="eager" />

	<!-- Overlay sombre pour la lisibilité du texte -->
	<div class="overview-overlay"></div>

	<!-- Contenu texte + boutons superposés -->
	<div class="overview-content">
		<h1 class="title">{title}</h1>
		{#if description}
			<p class="description">{description}</p>
		{/if}

		<div class="actions">
			{#if primaryActionText}
				<a href={playHref} class="btn primary" onclick={onPrimaryClick}>
					<svg viewBox="0 0 24 24" fill="currentColor" class="icon play-icon">
						<path d="M8 5v14l11-7z" />
					</svg>
					{primaryActionText}
				</a>
			{/if}

			{#if secondaryActionText}
				<button
					type="button"
					class="btn secondary"
					onclick={() => {
						isModalOpen = true;
						if (onSecondaryClick) onSecondaryClick();
					}}
				>
					<svg viewBox="0 0 24 24" fill="currentColor" class="icon info-icon">
						<path
							d="M12 2C6.48 2 2 6.48 2 12s4.48 10 10 10 10-4.48 10-10S17.52 2 12 2zm1 15h-2v-6h2v6zm0-8h-2V7h2v2z"
						/>
					</svg>
					{secondaryActionText}
				</button>
			{/if}
		</div>
	</div>
</div>

<!-- Modale d'informations (More infos) -->
{#if isModalOpen}
	<!-- svelte-ignore a11y_click_events_have_key_events -->
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div class="modal-backdrop" onclick={() => (isModalOpen = false)}>
		<dialog open class="modal-card" onclick={(e) => e.stopPropagation()}>
			<button class="close-btn" onclick={() => (isModalOpen = false)}>&times;</button>
			<h2>{title}</h2>
			<p>{description}</p>
		</dialog>
	</div>
{/if}

<style>
	.overview-container {
		position: relative;
		width: 100%;
		max-width: none;
		margin: 0 auto;
		aspect-ratio: 16 / 9;
		border-radius: 6px;
		overflow: hidden;
		color: #ffffff;
		box-shadow:
			0 8px 24px rgba(0, 0, 0, 0.4),
			0 0 8px 1px rgb(255 122 26 / 18%),
			0 0 16px 3px rgb(255 122 26 / 8%);
		transition: box-shadow 0.25s ease;
	}

	.overview-container:hover,
	.overview-container:focus-within {
		box-shadow:
			0 8px 24px rgba(0, 0, 0, 0.4),
			0 0 8px 2px rgb(255 122 26 / 65%),
			0 0 24px 6px rgb(255 122 26 / 30%);
	}

	.overview-bg {
		position: absolute;
		inset: 0;
		width: 100%;
		height: 100%;
		object-fit: cover;
		object-position: center;
		z-index: 1;
	}

	.overview-overlay {
		position: absolute;
		inset: 0;
		z-index: 2;
		background:
			linear-gradient(
				to top,
				rgba(0, 0, 0, 0.85) 0%,
				rgba(0, 0, 0, 0.4) 40%,
				rgba(0, 0, 0, 0.05) 100%
			),
			linear-gradient(to right, rgba(0, 0, 0, 0.75) 0%, transparent 60%);
	}

	.overview-content {
		position: relative;
		z-index: 3;
		display: flex;
		flex-direction: column;
		justify-content: flex-end;
		height: 100%;
		padding: clamp(1.5rem, 4vw, 3rem);
		max-width: 650px;
		box-sizing: border-box;
	}

	.title {
		margin: 0 0 0.75rem 0;
		font-size: clamp(2rem, 5vw, 3.75rem);
		font-weight: 800;
		line-height: 1.05;
		letter-spacing: -0.02em;
		text-transform: uppercase;
		text-shadow: 0 2px 10px rgba(0, 0, 0, 0.5);
	}

	.description {
		margin: 0 0 1.5rem 0;
		font-size: clamp(0.9rem, 1.8vw, 1.15rem);
		line-height: 1.4;
		opacity: 0.9;
		text-shadow: 0 1px 4px rgba(0, 0, 0, 0.5);
		display: -webkit-box;
		-webkit-line-clamp: 3;
    line-clamp: 3;
		-webkit-box-orient: vertical;
		overflow: hidden;
	}

  .actions {
    display: flex;
    gap: 0.75rem;
    align-items: center;
  }

  .btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.45rem;
    height: 22px;
    padding: 0 0.5rem;
    border: 1px solid rgb(255 173 92 / 65%);
    border-radius: 4px;
    background: #35242b;
    color: #ffad5c;
    font-weight: 700;
    font-size: 0.65rem;
    line-height: 1;
    text-decoration: none;
    cursor: pointer;
    transition: transform 0.15s ease, opacity 0.2s ease, background-color 0.2s ease, box-shadow 0.2s ease, border-color 0.2s ease;
    box-sizing: border-box;
  }

  .btn:hover {
    background: #462f38;
    border-color: rgb(255 173 92 / 90%);
    box-shadow: 0 0 8px rgb(255 173 92 / 25%);
    transform: scale(1.03);
  }

	.btn:active {
		transform: scale(0.97);
	}

  .btn.primary,
  .btn.secondary {
    border: 1px solid rgb(255 173 92 / 65%);
    background: #35242b;
    color: #ffad5c;
  }

  .btn.primary:hover,
  .btn.secondary:hover {
    background: #462f38;
    border-color: rgb(255 173 92 / 90%);
    box-shadow: 0 0 8px rgb(255 173 92 / 25%);
  }

  .icon {
    width: 0.85rem;
    height: 0.85rem;
  }

	/* Overlay / Modale */
	.modal-backdrop {
		position: fixed;
		inset: 0;
		z-index: 50;
		background: rgba(0, 0, 0, 0.75);
		display: flex;
		align-items: center;
		justify-content: center;
		backdrop-filter: blur(4px);
	}

	.modal-card {
		position: relative;
		background: #181818;
		color: #ffffff;
		padding: 2rem;
		border-radius: 12px;
		max-width: 500px;
		width: 90%;
		box-shadow: 0 10px 30px rgba(0, 0, 0, 0.5);
	}

	.close-btn {
		position: absolute;
		top: 1rem;
		right: 1rem;
		background: none;
		border: none;
		color: #fff;
		font-size: 1.5rem;
		cursor: pointer;
	}

	@media (max-width: 640px) {
		.overview-container {
			width: 100%;
			border-radius: 12px;
		}

    .actions {
      flex-direction: row;
      flex-wrap: wrap;
      align-items: center;
      gap: 0.5rem;
    }

    .btn {
      width: auto;
    }
  }

	@media (max-width: 767px) {
		.overview-container {
			aspect-ratio: auto;
			min-height: 360px;
		}

		.overview-content {
			height: auto;
			min-height: 360px;
		}

		.description {
			display: block;
			-webkit-line-clamp: unset;
			line-clamp: unset;
			-webkit-box-orient: initial;
			overflow: visible;
		}
	}
</style>
