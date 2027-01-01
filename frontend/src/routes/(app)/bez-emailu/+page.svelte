<script lang="ts">
	// The link in e-mails that turns them off, works without signing in
	import { page } from '$app/state';
	import { api, ApiError, errorText } from '#lib/api.ts';
	import { showToast } from '#lib/toasts.svelte.ts';

	let done = $state(false);

	async function stop() {
		try {
			await api.stopMail(page.url.searchParams.get('kod') ?? '');
			done = true;
		} catch (error) {
			const unknown = error instanceof ApiError && error.status === 404;
			showToast(unknown ? 'Tenhle odkaz už neplatí.' : errorText(error), 'error');
		}
	}
</script>

<svelte:head>
	<title>Vypnutí e-mailů – Slovosled</title>
	<meta name="referrer" content="no-referrer" />
</svelte:head>

<main>
	{#if done}
		<h1>E-maily jsou vypnuté</h1>
		<p>Zase zapnout je můžeš v <a href="/nastaveni">nastavení</a>.</p>
	{:else}
		<h1>Nechceš e-maily o tahu?</h1>
		<button class="button primary" onclick={stop}>Vypnout e-maily</button>
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		justify-items: center;
		align-content: center;
		gap: 1.1rem;
		min-height: calc(100svh - var(--topbar));
		padding: 24px 16px;
		text-align: center;
	}
</style>
