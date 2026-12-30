<script lang="ts">
	import type { RackTile } from '#lib/game/rack.ts';
	import { count } from '#lib/text.ts';
	import { SvelteSet } from 'svelte/reactivity';
	import Tile from '../Tile.svelte';
	import Dialog from './Dialog.svelte';

	type Props = {
		tiles: RackTile[];
		bagCount: number;
		onexchange: (letters: string) => void;
		onclose: () => void;
	};
	let { tiles, bagCount, onexchange, onclose }: Props = $props();

	const chosen = new SvelteSet<number>();

	function exchange() {
		const letters = tiles.filter((tile) => chosen.has(tile.id)).map((tile) => tile.letter);
		onclose();
		onexchange(letters.join(''));
	}
</script>

<Dialog title="Která písmena vyměnit?" {onclose}>
	<p>
		{#if bagCount === 0}
			Vak je prázdný, vyměnit už nic nejde.
		{:else}
			Výměna stojí tah. Ve vaku zbývá {count(bagCount, 'písmeno', 'písmena', 'písmen')}.
		{/if}
	</p>
	<div class="letters">
		{#each tiles as tile (tile.id)}
			<button
				class={{ chosen: chosen.has(tile.id) }}
				aria-pressed={chosen.has(tile.id)}
				disabled={bagCount === 0}
				onclick={() => (chosen.has(tile.id) ? chosen.delete(tile.id) : chosen.add(tile.id))}
			>
				<Tile letter={tile.letter} kind={chosen.has(tile.id) ? 'try' : 'placed'} />
			</button>
		{/each}
	</div>
	<div class="buttons">
		<button
			class="button primary"
			onclick={exchange}
			disabled={chosen.size === 0 || chosen.size > bagCount}
		>
			{chosen.size === 0
				? 'Vyber písmena'
				: `Vyměnit ${count(chosen.size, 'písmeno', 'písmena', 'písmen')}`}
		</button>
		<button class="button" onclick={onclose}>Zpět do hry</button>
	</div>
</Dialog>

<style>
	.letters {
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		gap: 6px;
		padding-top: 8px;
	}
	.letters button {
		padding: 0;
		border: 0;
		background: none;
		transition: translate 0.12s;
	}
	.chosen {
		translate: 0 -8px;
	}
</style>
