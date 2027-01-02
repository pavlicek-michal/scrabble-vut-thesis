<script lang="ts" module>
	import type { PlacedTile } from '#lib/types.ts';
	import type { TileKind } from './Tile.svelte';

	export type BoardTile = PlacedTile & {
		kind?: TileKind;
		/** Shows the bonus that the tile covers. */
		bonus?: boolean;
	};
</script>

<script lang="ts">
	// The board takes the width of its parent and scales with it.
	import { BOARD_SIZE, key, premiumAt } from '#lib/game/rules.ts';
	import type { Cursor } from '#lib/game/session.svelte.ts';
	import type { Snippet } from 'svelte';
	import Tile from './Tile.svelte';

	type Props = {
		tiles: BoardTile[];
		/** Key of the square under a dragged tile. */
		hovered?: number | null;
		cursor?: Cursor | null;
		/** Keys of squares to point out. */
		marked?: number[];
		/** Words that don't exist, every one gets a frame. */
		wrong?: PlacedTile[][];
		/** Points shown at one of the squares, and whether the words exist, if it is known. */
		badge?: { row: number; col: number; points: number; state?: 'right' | 'wrong' } | null;
		/** Content of a square without a tile. */
		empty?: Snippet<[row: number, col: number]>;
		/** The chosen letter, shown at the square under the mouse. */
		held?: { letter: string; joker: boolean } | null;
		/** A square was clicked. */
		onsquare?: (row: number, col: number) => void;
	};
	let {
		tiles,
		hovered = null,
		cursor = null,
		marked = [],
		wrong = [],
		badge = null,
		empty,
		held = null,
		onsquare
	}: Props = $props();

	const byKey = $derived(new Map(tiles.map((tile) => [key(tile.row, tile.col), tile])));
	const INDEXES = Array.from({ length: BOARD_SIZE }, (_, i) => i);
	const LABELS = {
		'double-word': '2s',
		'triple-word': '3s',
		'double-letter': '2p',
		'triple-letter': '3p'
	};

	/** The free square under the mouse. */
	let pointed: number | null = $state(null);
	function point(event: PointerEvent) {
		if (event.pointerType !== 'mouse') return;
		const square = (event.target as Element).closest<HTMLElement>('[data-square]');
		const free = square && !square.querySelector('[data-tile]');
		pointed = free ? Number(square.dataset.square) : null;
	}

	function click(event: MouseEvent) {
		const square = (event.target as Element).closest<HTMLElement>('[data-square]');
		// the player's tiles have their own reaction to a click
		if (!square || (event.target as Element).closest('[data-tile]')) return;
		const index = Number(square.dataset.square);
		onsquare?.(Math.floor(index / BOARD_SIZE), index % BOARD_SIZE);
	}
</script>

<!-- The keyboard is handled by the game page: letters are typed without focusing the board. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div
	class={['board', { playable: onsquare }]}
	onclick={click}
	onpointerover={point}
	onpointerleave={() => (pointed = null)}
>
	<div class="grid">
		<span></span>
		{#each INDEXES as col (col)}
			<span class="label">{String.fromCharCode(65 + col)}</span>
		{/each}
		{#each INDEXES as row (row)}
			<span class="label">{row + 1}</span>
			{#each INDEXES as col (col)}
				{const square = $derived(key(row, col))}
				{const tile = $derived(byKey.get(square))}
				{const premium = $derived(premiumAt(row, col))}
				<div
					class={[
						'square',
						row === 7 && col === 7 ? 'center' : premium,
						{
							hovered: hovered === square,
							marked: marked.includes(square)
						}
					]}
					data-square={square}
				>
					{#if tile}
						<Tile letter={tile.letter} joker={tile.joker} kind={tile.kind} />
						{#if tile.bonus && premium}
							<span class={['bonus', premium]}>{LABELS[premium]}</span>
						{/if}
					{:else}
						{#if row === 7 && col === 7}
							<span class="premium">★</span>
						{:else if premium}
							<span class="premium">{LABELS[premium]}</span>
						{/if}
						{#if cursor?.row === row && cursor.col === col}
							<span class={['cursor', cursor.direction]}></span>
						{/if}
						{@render empty?.(row, col)}
						{#if held && pointed === square}
							<div class="held"><Tile {...held} kind="rack" /></div>
						{/if}
					{/if}
					{#if badge?.row === row && badge.col === col}
						<span class={['badge', badge.state, { edge: col === BOARD_SIZE - 1 }]}>
							{badge.points}
						</span>
					{/if}
				</div>
			{/each}
		{/each}
		{#each wrong as word (`${key(word[0]!.row, word[0]!.col)}-${key(word.at(-1)!.row, word.at(-1)!.col)}`)}
			{const first = $derived(word[0]!)}
			{const last = $derived(word.at(-1)!)}
			<!-- lines counted from the end, because a phone has no labels at the start -->
			<div
				class="frame"
				style:grid-row="{first.row - BOARD_SIZE - 1} / {last.row - BOARD_SIZE}"
				style:grid-column="{first.col - BOARD_SIZE - 1} / {last.col - BOARD_SIZE}"
			></div>
		{/each}
	</div>
</div>

<style>
	.board {
		container-type: inline-size;
		width: 100%;
		position: relative;
	}
	/* a tile on its way out of the board stays above everything */
	.board:has(:global([data-moving])) {
		z-index: 5;
	}
	.grid {
		position: relative;
		display: grid;
		grid-template-columns: 3cqi repeat(15, minmax(0, 1fr));
		grid-template-rows: auto repeat(15, auto);
		gap: 0.4cqi;
		padding: 0.6cqi 1.6cqi 1.6cqi 0.6cqi;
		border-radius: 1.4cqi;
		background-color: var(--board-frame);
	}
	.label {
		display: grid;
		place-items: center;
		min-height: 3cqi;
		color: var(--board-label);
		font-size: max(1.7cqi, 8px);
		font-weight: 600;
		line-height: 1;
	}
	/* there every bit of the width counts */
	@media (max-width: 480px) {
		.grid {
			grid-template-columns: repeat(15, minmax(0, 1fr));
			grid-template-rows: repeat(15, auto);
			padding: 1cqi;
		}
		.grid > span {
			display: none;
		}
	}
	.square {
		position: relative;
		aspect-ratio: 1;
		border-radius: 0.6cqi;
		background-color: var(--board);
	}
	.playable .square {
		cursor: pointer;
	}
	@media (hover: hover) {
		.playable .square:hover::before {
			content: '';
			position: absolute;
			inset: 0;
			border-radius: inherit;
			background-color: rgb(0 0 0 / 0.14);
		}
	}
	/* above its square, a click puts it down */
	.held {
		position: absolute;
		inset: 0;
		z-index: 2;
		border-radius: 11%;
		box-shadow: 0 0.9cqi 1.2cqi rgb(0 0 0 / 0.4);
		translate: 0 -10%;
		pointer-events: none;
	}
	.center,
	.triple-letter {
		background-color: var(--letter-3);
	}
	.double-letter {
		background-color: var(--letter-2);
	}
	.double-word {
		background-color: var(--word-2);
	}
	.triple-word {
		background-color: var(--word-3);
	}
	.premium {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		color: rgb(0 0 0 / 0.42);
		font-size: 2.6cqi;
		font-weight: 650;
		line-height: 1;
	}
	.center .premium {
		color: #ffd361;
		font-size: 4.4cqi;
	}
	.hovered {
		box-shadow: inset 0 0 0 0.6cqi var(--trial);
	}
	.marked {
		outline: 0.5cqi solid #fff;
		z-index: 1;
	}

	/* around a wrong word, above its tiles */
	.frame {
		position: absolute;
		inset: -0.3cqi;
		z-index: 2;
		border: 0.6cqi solid var(--error);
		border-radius: 0.9cqi;
		pointer-events: none;
	}

	.cursor {
		position: absolute;
		inset: 0;
		display: grid;
		place-items: center;
		border-radius: inherit;
		background-color: var(--trial);
	}
	.cursor::after {
		content: '';
		width: 46%;
		aspect-ratio: 1;
		background-color: #fff;
		clip-path: polygon(0 35%, 50% 35%, 50% 5%, 100% 50%, 50% 95%, 50% 65%, 0 65%);
	}
	.cursor.vertical::after {
		rotate: 90deg;
	}

	.bonus {
		position: absolute;
		top: -1.1cqi;
		right: -1.1cqi;
		z-index: 2;
		padding: 0.45cqi 0.6cqi;
		border-radius: 0.9cqi;
		box-shadow: 0 0 0 0.3cqi #fff;
		color: #14291a;
		font-size: max(1.9cqi, 8.5px);
		font-weight: 700;
		line-height: 1;
		pointer-events: none;
	}

	.badge {
		position: absolute;
		right: -1.4cqi;
		bottom: -1.4cqi;
		z-index: 3;
		min-width: 3.6cqi;
		padding: 0.5cqi 0.8cqi;
		border-radius: 1.2cqi;
		background-color: #fff;
		color: #14291a;
		box-shadow: 0 0 0 0.4cqi var(--board-edge);
		font-size: max(2.3cqi, 11px);
		font-weight: 700;
		line-height: 1;
		text-align: center;
		pointer-events: none;
	}
	/* small tiles: next to the letter, not over it */
	@container (max-width: 480px) {
		.badge {
			translate: 30% 60%;
		}
		/* it mustn't make the page wider than the screen */
		.badge.edge {
			right: 0;
			translate: 0 60%;
		}
	}
	.badge.right {
		background-color: #14702a;
		color: #fff;
	}
	.badge.wrong {
		background-color: #b3141d;
		color: #fff;
		text-decoration: line-through;
	}
</style>
