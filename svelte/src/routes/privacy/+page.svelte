<!--
  +page.svelte - svelte
  Copyright (C) 2026 Clifton Toaster Reid
  
  This program is free software: you can redistribute it and/or modify
  it under the terms of the GNU Affero General Public License as
  published by the Free Software Foundation, either version 3 of the
  License, or (at your option) any later version.
  
  This program is distributed in the hope that it will be useful,
  but WITHOUT ANY WARRANTY; without even the implied warranty of
  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
  GNU Affero General Public License for more details.
  
  You should have received a copy of the GNU Affero General Public License
  along with this program. If not, see <https://www.gnu.org/licenses/>.
 -->

<script lang="ts">
  import * as m from '$lib/paraglide/messages.js';
  import '$lib/components/chat/css/home.scss';
</script>

<svelte:head>
  <title>{m.legal_privacy_title()}</title>
</svelte:head>

<div class="home-layout">
  <article class="legal-container">
    <header class="legal-header">
      <h1>{m.legal_privacy_title()}</h1>
      <p class="legal-updated">{m.legal_last_updated()}</p>
    </header>

    <section class="legal-section">
      <h2>{m.legal_privacy_s1_title()}</h2>
      <p>{m.legal_privacy_s1_body()}</p>
      <ul>
        <li>{m.legal_privacy_s1_item1()}</li>
        <li>{m.legal_privacy_s1_item2()}</li>
        <li>{m.legal_privacy_s1_item3()}</li>
        <li>{m.legal_privacy_s1_item4()}</li>
      </ul>
    </section>

    <section class="legal-section">
      <h2>{m.legal_privacy_s2_title()}</h2>
      <p>{m.legal_privacy_s2_body()}</p>
    </section>

    <section class="legal-section">
      <h2>{m.legal_privacy_s3_title()}</h2>
      <p>{m.legal_privacy_s3_body()}</p>
    </section>

    <section class="legal-section">
      <h2>{m.legal_privacy_s4_title()}</h2>
      <p>{m.legal_privacy_s4_body()}</p>
    </section>

    <nav class="legal-nav" aria-label={m.legal_nav_label()}>
      <a href="/">{m.legal_back_home()}</a>
      <a href="/terms">{m.legal_terms_title()}</a>
    </nav>
  </article>
</div>

<style>
  .legal-container {
    max-width: 52rem;
    margin: 2rem auto;
    padding: 2rem;
    background: #18181b;
    border: 1px solid rgba(255, 255, 255, 0.1);
    border-radius: 0.75rem;
    color: #f4f4f5;
    line-height: 1.65;
  }

  .legal-header {
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
    padding-bottom: 1rem;
    margin-bottom: 1.75rem;
  }

  .legal-header h1 {
    margin: 0 0 0.4rem;
    font-size: 1.75rem;
    color: #ffad5c;
  }

  .legal-updated {
    margin: 0;
    font-size: 0.875rem;
    color: #a1a1aa;
  }

  .legal-section {
    margin-bottom: 1.5rem;
  }

  .legal-section h2 {
    margin: 0 0 0.5rem;
    font-size: 1.15rem;
    color: #ffffff;
  }

  .legal-section p,
  .legal-section li {
    color: #d4d4d8;
    font-size: 0.95rem;
  }

  .legal-section ul {
    margin: 0.5rem 0 0;
    padding-left: 1.25rem;
  }

  .legal-nav {
    display: flex;
    gap: 1.5rem;
    margin-top: 2rem;
    padding-top: 1.25rem;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
  }

  .legal-nav a {
    color: #ffad5c;
    text-decoration: none;
    font-size: 0.925rem;
    font-weight: 500;
  }

  .legal-nav a:hover {
    text-decoration: underline;
  }
</style>