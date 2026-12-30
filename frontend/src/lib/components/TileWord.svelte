<script lang="ts">
	// A word written with tiles
	import Tile, { type TileKind } from './Tile.svelte';

	type Props = { word: string; size?: string; kind?: TileKind };
	let { word, size = '2rem', kind = 'placed' }: Props = $props();
</script>

<span class="word" style:--size={size} role="img" aria-label={word}>
	{#each word as letter, index (index)}
		<Tile {letter} joker={letter === '*'} {kind} />
	{/each}
</span>

<style>
	.word {
		display: inline-grid;
		grid-auto-flow: column;
		grid-auto-columns: var(--size);
		gap: calc(var(--size) * 0.06);
	}
</style>
