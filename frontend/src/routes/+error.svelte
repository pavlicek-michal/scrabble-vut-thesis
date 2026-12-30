<script lang="ts">
	import { page } from '$app/state';
	import TileWord from '#lib/components/TileWord.svelte';
</script>

<main>
	<TileWord word={page.status === 404 ? 'NIC*TU' : 'CHYBA'} size="min(4rem, 13vw)" />
	<h1>{page.status === 404 ? 'Tady nic není' : 'Něco se nepovedlo'}</h1>
	{#if page.status !== 404}<p>{page.error?.message}</p>{/if}
	<a class="button primary" href="/">Na hlavní stránku</a>
</main>

<style>
	main {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: 1.2rem;
		min-height: 80dvh;
		padding: 20px;
		text-align: center;
	}
</style>
