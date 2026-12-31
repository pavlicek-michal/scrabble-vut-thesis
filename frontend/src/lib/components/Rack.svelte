<script lang="ts">
	// The player's letters and buttons for the moves
	import type { Snippet } from 'svelte';
	import { moveTiles } from '#lib/game/motion.ts';
	import type { RackTile } from '#lib/game/rack.ts';
	import type { GameSession } from '#lib/game/session.svelte.ts';
	import Icon from './Icon.svelte';

	type Dialog = 'skip' | 'exchange';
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
	{#if nothingLaid}
		<button
			class="tool"
			onclick={() => moveTiles(() => session.shuffle())}
			aria-label="Zamíchat písmena"
			title="Zamíchat písmena"
		>
			<Icon name="shuffle" />
		</button>
	{:else}
		<button
			class="tool"
			onclick={() => moveTiles(() => session.takeBackAll())}
			aria-label="Vrátit písmena"
			title="Vrátit písmena (Esc)"
		>
			<Icon name="recall" />
		</button>
	{/if}
</div>

<div class="actions">
	<button class="button" onclick={() => ondialog('exchange')} disabled={!session.canPlay}>
		<Icon name="exchange" /> Vyměnit
	</button>
	<button class="button" onclick={() => ondialog('skip')} disabled={!session.canPlay}>
		<Icon name="skip" /> Vynechat
	</button>
	<button class="button play" onclick={onplay} disabled={!session.canPlay || !session.playable}>
		Zahrát{session.attempt && session.playable ? ` za ${session.attempt.points}` : ''}
	</button>
</div>

<style>
	.rack {
		position: relative;
		z-index: 1;
		display: grid;
		grid-template-columns: repeat(8, minmax(0, 1fr));
		gap: 1.2%;
		width: min(100%, 540px);
		margin-inline: auto;
		padding: 7px 8px;
		border-radius: var(--radius);
		background-color: var(--wood);
		border: 2px solid var(--wood-edge);
		border-bottom-width: 7px;
	}
	.rack:has(:global([data-moving])) {
		z-index: 5;
	}
	.slot {
		grid-row: 1;
		aspect-ratio: 1;
		border-radius: 11%;
		background-color: rgb(0 0 0 / 0.13);
	}
	/* by the width of a slot and the gap */
	.sorting .place {
		translate: calc(var(--shift) * 110.5%);
		transition: translate 0.15s ease-out;
	}
	.tool {
		grid-row: 1;
		grid-column: 8;
		display: grid;
		place-items: center;
		padding: 0;
		border: 0;
		border-radius: 11%;
		background: none;
		color: light-dark(#4a3310, #ffe9c4);
	}
	.tool:hover {
		background-color: rgb(0 0 0 / 0.15);
	}
	.actions {
		display: grid;
		grid-template-columns: 1fr 1fr 1.5fr;
		gap: 8px;
		width: min(100%, 540px);
		margin-inline: auto;
	}
	.actions .button {
		padding-inline: 0.3em;
		white-space: nowrap;
	}
	.play {
		--face: var(--play);
		--edge: var(--play-edge);
		color: #2b1f00;
		font-size: 1.1rem;
		font-weight: 700;
	}
	.play:hover:not(:disabled) {
		--face: #ffd76a;
	}
	/* nothing to play yet: an empty place for the button */
	.play:disabled {
		border: 2px dashed var(--line);
		background: none;
		box-shadow: none;
		color: var(--ink-soft);
		opacity: 1;
	}
	@media (max-width: 480px) {
		.rack {
			padding-block: 5px;
			border-bottom-width: 5px;
		}
		.actions .button {
			min-height: 44px;
		}
		.actions .button {
			font-size: 0.9rem;
		}
	}
</style>
