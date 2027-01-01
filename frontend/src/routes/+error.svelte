<script lang="ts">
	import { page } from '$app/state';
	import { api } from '#lib/api.ts';
	import { server } from '#lib/connection.svelte.ts';
	import TileWord from '#lib/components/TileWord.svelte';

	/** The server is a home computer, it may be only asleep. */
	const outage = $derived(page.status === 503);
	const title = $derived(page.status === 404 ? 'Tady nic není' : 'Něco se nepovedlo');
	const RETRY = 10_000;
	let trying = $state(false);

	async function retry() {
		if (document.hidden || trying) return;
		trying = true;
		await api.me(fetch).catch(() => null);
		if (server.reachable) location.reload();
		else trying = false;
	}
	$effect(() => {
		if (!outage) return;
		const timer = setInterval(retry, RETRY);
		document.addEventListener('visibilitychange', retry);
		window.addEventListener('online', retry);
		return () => {
			clearInterval(timer);
			document.removeEventListener('visibilitychange', retry);
			window.removeEventListener('online', retry);
		};
	});
</script>

<svelte:head><title>{title} – Slovosled</title></svelte:head>

<main>
	<TileWord word={page.status === 404 ? 'NIC*TU' : 'CHYBA'} size="min(4rem, 13vw)" />
	<h1>{title}</h1>
	{#if page.status !== 404}<p>{page.error?.message}</p>{/if}
	{#if outage}
		<p>Hra je v bezpečí. Jakmile se server vrátí, stránka se sama otevře.</p>
		<button class="button primary" onclick={retry} disabled={trying}>Zkusit znovu</button>
		<a href="/">Na hlavní stránku</a>
	{:else}
		<a class="button primary" href="/">Na hlavní stránku</a>
	{/if}
</main>

<style>
	main {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: 1.2rem;
		min-height: 80svh;
		padding: 20px;
		text-align: center;
	}
</style>
