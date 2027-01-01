<script lang="ts">
	// The player's letters and buttons for the moves
	import type { Snippet } from 'svelte';
	import { moveTiles } from '#lib/game/motion.ts';
	import type { RackTile } from '#lib/game/rack.ts';
	import type { GameSession } from '#lib/game/session.svelte.ts';
	import Icon from './Icon.svelte';

	type Dialog = 'more' | 'exchange';
	type Props = {
		session: GameSession;
		tile: Snippet<[RackTile]>;
		onplay: () => void;
		ondialog: (dialog: Dialog) => void;
	};
	let { session, tile, onplay, ondialog }: Props = $props();

	const nothingLaid = $derived(session.tiles.every((tile) => !tile.square));

	/** While a tile is dragged above the rack, the others make room for it. */
	function shift(index: number): number {
		if (!session.sorting) return 0;
		const { id, to } = session.sorting;
		const from = session.tiles.findIndex((tile) => tile.id === id);
		if (index > from && index <= to) return -1;
		if (index < from && index >= to) return 1;
		return 0;
	}
</script>

<div class={['rack', { sorting: session.sorting }]}>
	{#each session.tiles as rackTile, index (rackTile.id)}
		<div class="slot" data-slot>
			{#if !rackTile.square}
				<div class="place" style:--shift={shift(index)}>
					{@render tile(rackTile)}
				</div>
			{/if}
		</div>
	{/each}
</div>

<div class="actions">
	{#if nothingLaid}
		<button class="tool" onclick={() => moveTiles(() => session.shuffle())}>
			<Icon name="shuffle" /> Zamíchat
		</button>
	{:else}
		<button
			class="tool"
			onclick={() => moveTiles(() => session.takeBackAll())}
			aria-label="Vrátit písmena"
		>
			<Icon name="recall" /> Vrátit
		</button>
	{/if}
	<button
		class="tool save"
		onclick={() => moveTiles(() => session.savePlay())}
		disabled={!session.confirmed || !session.canLay}
		title="Uložit slovo stranou a zkoušet další"
	>
		<Icon name="save" /> Uložit
	</button>
	<button class="tool" onclick={() => ondialog('exchange')} disabled={!session.canPlay}>
		<Icon name="exchange" /> Vyměnit
	</button>
	<button class="tool" onclick={() => ondialog('more')}><Icon name="more" /> Další</button>
	<button class="button play" onclick={onplay} disabled={!session.canPlay || !session.playable}>
		Zahrát{session.attempt && session.playable ? ` za ${session.attempt.points}` : ''}
	</button>
</div>

<style>
	.rack,
	.actions {
		width: min(100%, 470px);
		margin-inline: auto;
	}
	.rack {
		position: relative;
		z-index: 1;
		display: grid;
		grid-template-columns: repeat(7, minmax(0, 1fr));
		gap: 1.4%;
		padding: 6px 7px 11px;
		border-radius: 12px;
		background-color: var(--wood);
		box-shadow: inset 0 -5px 0 var(--wood-edge);
	}
	.rack:has(:global([data-moving])) {
		z-index: 5;
	}
	.slot {
		grid-row: 1;
		aspect-ratio: 1;
		border-radius: 11%;
		background-color: rgb(0 0 0 / 0.1);
	}
	/* by the width of a slot and the gap */
	.sorting .place {
		translate: calc(var(--shift) * 110.5%);
		transition: translate 0.15s ease-out;
	}
	.actions {
		display: grid;
		grid-template-columns: repeat(3, 62px) 1fr;
		gap: 4px;
	}
	/* on a phone there is no room for it */
	.actions .save {
		display: none;
	}
	@media (min-width: 900px) and (pointer: fine) {
		.actions {
			grid-template-columns: repeat(4, 60px) 1fr;
		}
		.actions .save {
			display: grid;
		}
	}
	.tool {
		display: grid;
		place-items: center;
		align-content: center;
		gap: 2px;
		min-height: 54px;
		padding: 0;
		border: 0;
		border-radius: var(--radius);
		background: none;
		color: var(--ink);
		font-size: 0.75rem;
		font-weight: 600;
		line-height: 1;
	}
	.tool :global(svg) {
		font-size: 1.1rem;
	}
	.tool:hover:not(:disabled) {
		background-color: var(--soft);
	}
	.tool:disabled {
		opacity: 0.4;
	}
	.actions .play {
		margin-left: 4px;
		padding-inline: 0.3em;
		font-size: 1.15rem;
		font-weight: 700;
		white-space: nowrap;
	}
	/* nothing to play yet: an empty place for the button */
	.play:disabled {
		padding-bottom: 0.4em;
		background-color: var(--sunken);
		box-shadow: none;
		color: var(--ink-soft);
		opacity: 1;
	}
</style>
