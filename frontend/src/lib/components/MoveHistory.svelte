<script lang="ts">
	import { coordinates, key } from '#lib/game/rules.ts';
	import { plainWord, playerName } from '#lib/text.ts';
	import type { Game } from '#lib/types.ts';

	type Props = {
		game: Game;
		/** Called with the squares of the word under the mouse. */
		onmark: (squares: number[]) => void;
		/** Number of the move that is on the board, from 1. */
		chosen: number | null;
		onchoose: (number: number) => void;
	};
	let { game, onmark, chosen, onchoose }: Props = $props();

	// a score sheet: a column for each player, a row for each round, the newest on top
	const rounds = $derived(Math.ceil(game.moves.length / 2));
	const moves = $derived(
		game.moves
			.map((move, index) => ({
				move,
				number: index + 1,
				row: rounds - Math.floor(index / 2)
			}))
			.toReversed()
	);

	/** All squares of the word, including the letters that were there before. */
	function squares(move: Game['moves'][number]): number[] {
		if (move.type !== 'play') return [];
		return [...plainWord(move.word)].map((_, i) =>
			move.direction === 'horizontal' ? key(move.row, move.col + i) : key(move.row + i, move.col)
		);
	}
</script>

{#if moves.length}
	<section>
		<h2 class="visually-hidden">Tahy</h2>
		<ol reversed>
			{#each moves as { move, number, row } (number)}
				<li
					class={[
						'move',
						{ mine: move.mine, latest: number === game.moves.length, chosen: number === chosen }
					]}
					style:grid-row={row}
					onpointerenter={() => onmark(squares(move))}
					onpointerleave={() => onmark([])}
				>
					<button aria-pressed={number === chosen} onclick={() => onchoose(number)}>
						{#if move.type === 'play'}
							<span class="word" title={coordinates(move)}>{plainWord(move.word)}</span>
							<span class="points">+{move.points}</span>
						{:else}
							<span class="other">
								{#if move.type === 'pass'}
									vynecháno
								{:else if move.type === 'exchange'}
									výměna {move.count}
								{:else}
									vzdáno
								{/if}
							</span>
						{/if}
						<span class="visually-hidden">{playerName(move.mine ? game.me : game.opponent)}</span>
					</button>
				</li>
			{/each}
		</ol>
	</section>
{/if}

<style>
	section {
		display: flex;
		flex: 0 1 auto;
		flex-direction: column;
		min-height: 90px;
		overflow: hidden;
		border-radius: 14px;
		background-color: var(--surface);
	}
	ol {
		position: relative;
		display: grid;
		grid-template-columns: 1fr 1fr;
		align-content: start;
		scrollbar-width: thin;
		overflow-y: auto;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	ol:empty {
		display: none;
	}
	.move {
		grid-column: 2;
		min-width: 0;
		border-top: 1px solid var(--line);
	}
	button {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.5rem;
		width: 100%;
		padding: 0.4rem 0.9rem;
		border: 0;
		background: none;
		text-align: left;
	}
	button:focus-visible {
		outline-offset: -3px; /* the list would cut it off */
	}
	.mine {
		grid-column: 1;
	}
	.move:hover {
		background-color: color-mix(in oklab, var(--surface), var(--trial) 22%);
	}
	.latest {
		background-color: color-mix(in oklab, var(--surface), var(--them) 16%);
	}
	.latest.mine {
		background-color: color-mix(in oklab, var(--surface), var(--me) 16%);
	}
	.move.chosen {
		background-color: var(--trial);
	}
	.move.chosen :is(button, .points, .other) {
		color: #fff;
	}
	.word {
		overflow: hidden;
		font: 700 1.1rem var(--display);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.other {
		color: var(--ink-soft);
	}
	.points {
		color: var(--them);
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
	.mine .points {
		color: var(--me);
	}
</style>
