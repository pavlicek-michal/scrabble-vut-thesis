<script lang="ts">
	import { coordinates, key } from '#lib/game/rules.ts';
	import { plainWord, playerName } from '#lib/text.ts';
	import type { Game } from '#lib/types.ts';

	type Props = {
		game: Game;
		/** Called with the squares of the word under the mouse. */
		onmark: (squares: number[]) => void;
	};
	let { game, onmark }: Props = $props();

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

<section>
	<h2 class="visually-hidden">Tahy</h2>
	{#if moves.length === 0}
		<p>Zatím nikdo nehrál.</p>
	{/if}
	<ol reversed>
		{#each moves as { move, number, row } (number)}
			<li
				class={['move', { mine: move.mine, latest: number === game.moves.length }]}
				style:grid-row={row}
				onpointerenter={() => onmark(squares(move))}
				onpointerleave={() => onmark([])}
			>
				{#if move.type === 'play'}
					{const word = $derived(plainWord(move.word))}
					<span class="word">
						<a
							href="https://prirucka.ujc.cas.cz/?slovo={encodeURIComponent(word.toLowerCase())}"
							target="_blank"
							rel="noopener noreferrer"
							title="{word} na {coordinates(move)}, otevřít v Internetové jazykové příručce"
						>
							{word}
						</a>
					</span>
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
			</li>
		{/each}
	</ol>
</section>

<style>
	section {
		display: flex;
		flex: 0 1 auto;
		flex-direction: column;
		min-height: 90px;
		overflow: hidden;
		border: 2px solid var(--line);
		border-radius: var(--radius);
		background-color: var(--surface);
	}
	p {
		padding: 0.6rem 0.9rem;
		color: var(--ink-soft);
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
		display: flex;
		grid-column: 2;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.5rem;
		min-width: 0;
		padding: 0.35rem 0.9rem;
		border-bottom: 1px solid var(--line);
		border-left: 2px solid var(--line);
	}
	.mine {
		grid-column: 1;
		border-left: 0;
	}
	.move:hover {
		background-color: color-mix(in oklab, var(--surface), var(--trial) 22%);
	}
	.latest {
		box-shadow: inset 5px 0 0 var(--them);
		background-color: color-mix(in oklab, var(--surface), var(--them) 16%);
	}
	.latest.mine {
		box-shadow: inset 5px 0 0 var(--me);
		background-color: color-mix(in oklab, var(--surface), var(--me) 16%);
	}
	.word {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	a {
		color: inherit;
		font: 700 1.1rem var(--display);
		text-decoration: none;
	}
	a:hover {
		text-decoration: underline;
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
