<script lang="ts">
	import type { PageProps } from './$types';
	import GamePage from './GamePage.svelte';

	let { data }: PageProps = $props();
</script>

<!-- a different game starts with a fresh state -->
{#key data.game.id}
	<GamePage game={data.game} />
{/key}
