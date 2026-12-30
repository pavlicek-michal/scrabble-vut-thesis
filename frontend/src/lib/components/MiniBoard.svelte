<script lang="ts">
	// Preview of a game in the list of games
	import { boardAfter, BOARD_SIZE, premiumAt } from '#lib/game/rules.ts';
	import type { Move } from '#lib/types.ts';

	let { moves }: { moves: Move[] } = $props();

	const tiles = $derived([...boardAfter(moves).values()]);
	const PREMIUMS = Array.from({ length: BOARD_SIZE ** 2 }, (_, i) => {
		const [x, y] = [i % BOARD_SIZE, Math.floor(i / BOARD_SIZE)];
		return { x, y, premium: premiumAt(y, x) };
	}).filter(({ premium }) => premium);
</script>

<svg viewBox="-0.4 -0.4 15.8 15.8" aria-hidden="true">
	<rect class="frame" x="-0.4" y="-0.4" width="15.8" height="15.8" rx="0.7" />
	<rect class="board" width="15" height="15" rx="0.3" />
	{#each PREMIUMS as { x, y, premium } (`${x},${y}`)}
		<rect class={premium} {x} {y} width="1" height="1" />
	{/each}
	{#each tiles as { row, col, letter } (`${row},${col}`)}
		<rect class="tile" x={col + 0.04} y={row + 0.04} width="0.92" height="0.92" rx="0.15" />
		<text x={col + 0.5} y={row + 0.79}>{letter}</text>
	{/each}
</svg>

<style>
	svg {
		display: block;
		width: 100%;
	}
	.frame {
		fill: var(--board-frame);
	}
	.board {
		fill: var(--board);
	}
	.triple-letter {
		fill: var(--letter-3);
	}
	.double-letter {
		fill: var(--letter-2);
	}
	.double-word {
		fill: var(--word-2);
	}
	.triple-word {
		fill: var(--word-3);
	}
	.tile {
		fill: var(--tile);
	}
	text {
		fill: #fff;
		font: 700 0.76px var(--display);
		text-anchor: middle;
	}
</style>
