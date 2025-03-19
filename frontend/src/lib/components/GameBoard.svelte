<script>
	import { draggingStore } from '$lib/stores/draggingStore.svelte.js';
	import Tile from './Tile.svelte';

	let { tiles } = $props();
	// Define tile configurations in a single object
	const TILE_CONFIG = {
		doubleWord: [
			[1, 1],
			[2, 2],
			[3, 3],
			[4, 4],
			[1, 13],
			[2, 12],
			[3, 11],
			[4, 10],
			[13, 1],
			[12, 2],
			[11, 3],
			[10, 4],
			[13, 13],
			[12, 12],
			[11, 11],
			[10, 10]
		],
		tripleWord: [
			[0, 0],
			[0, 7],
			[0, 14],
			[7, 0],
			[7, 14],
			[14, 0],
			[14, 7],
			[14, 14]
		],
		doubleLetter: [
			[6, 2],
			[8, 2],
			[2, 6],
			[6, 6],
			[8, 6],
			[12, 6],
			[2, 8],
			[6, 8],
			[8, 8],
			[12, 8],
			[6, 12],
			[8, 12],
			[0, 3],
			[0, 11],
			[3, 0],
			[3, 14],
			[11, 0],
			[11, 14],
			[14, 3],
			[14, 11],
			[3, 7],
			[11, 7],
			[7, 3],
			[7, 11]
		],
		tripleLetter: [
			[5, 1],
			[9, 1],
			[1, 5],
			[5, 5],
			[9, 5],
			[13, 5],
			[1, 9],
			[5, 9],
			[9, 9],
			[13, 9],
			[5, 13],
			[9, 13]
		]
	};

	// Initialize board grid
	const boardGrid = Array.from({ length: 15 }, (_, x) =>
		Array.from({ length: 15 }, () => ({ letterElement: null }))
	);

	// Helper function for tile classes
	const getTileClasses = (x, y) => {
		const classes = ['tile'];
		if (x === 7 && y === 7) classes.push('center');
		if (TILE_CONFIG.doubleWord.some(([a, b]) => a === x && b === y)) classes.push('double-word');
		if (TILE_CONFIG.tripleWord.some(([a, b]) => a === x && b === y)) classes.push('triple-word');
		if (TILE_CONFIG.doubleLetter.some(([a, b]) => a === x && b === y))
			classes.push('double-letter');
		if (TILE_CONFIG.tripleLetter.some(([a, b]) => a === x && b === y))
			classes.push('triple-letter');
		return classes.join(' ');
	};

	// Board constants
	const BOARD_SIZE = 15;
	const COLUMN_LABELS = 'ABCDEFGHIJKLMNO'.split('');
	const ROW_LABELS = Array.from({ length: BOARD_SIZE }, (_, i) => (i + 1).toString());

	// Manual subscription to draggingStore if needed
	let draggingState = { dragging: false, hoveredTile: null };
</script>

<div class="board-container">
	<div class="game-grid">
		<div class="column-labels">
			{#each COLUMN_LABELS as label}
				<div>{label}</div>
			{/each}
		</div>
		<div class="row-labels">
			{#each ROW_LABELS as label}
				<div>{label}</div>
			{/each}
		</div>
		{#each { length: BOARD_SIZE } as _, x}
			{#each { length: BOARD_SIZE } as _, y}
				<div
					class={getTileClasses(x, y) + (draggingStore.dragging ? ' hoverable' : '')}
					id={`x-${x}:y-${y}`}
					bind:this={boardGrid[x][y].letterElement}
					onmouseover={() => {
						draggingStore.hoveredTile = boardGrid[x][y];
					}}
					onmouseout={() => {
						draggingStore.hoveredTile = null;
					}}
					onfocus={() => {
						draggingStore.hoveredTile = boardGrid[x][y];
					}}
					onblur={() => {
						draggingStore.hoveredTile = null;
					}}
					aria-grabbed={draggingState.dragging}
					role="button"
					tabindex="0"
				>
					{#each tiles as tile}
						{#if tile.getPosition().row === x && tile.getPosition().col === y}
							<Tile letter={tile.getLetter()} placed={true} />
						{/if}
					{/each}
				</div>
			{/each}
		{/each}
	</div>
</div>

<style>
	.board-container {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		gap: 30px;
		padding-bottom: 20px;
	}
	.game-grid {
		display: grid;
		grid-template-columns: repeat(15, 1fr);
		justify-content: center;
		align-content: center;
		width: fit-content;
		position: relative;
		z-index: 1;
	}

	.hoverable:hover {
		transition: background-color 0.2s ease;
		background-color: #c7a346;
	}
	.tile {
		background-color: var(--primary);
		border-radius: var(--border-radius);
		width: var(--letter-size);
		height: var(--letter-size);
		position: relative;
		border-right: 2px solid var(--bg-color);
		border-left: 1px solid var(--bg-color);
		border-top: 1px solid var(--bg-color);
		border-bottom: 2px solid var(--bg-color);
	}
	.tile::after {
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		font-size: 1.5rem;
		font-weight: bold;
		font-family: 'Segoe UI', Tahoma, Geneva, Verdana, sans-serif;
	}
	.center {
		background-color: var(--p3) !important;
	}
	.center::after {
		content: '🌟';
	}
	.double-word {
		background-color: var(--s2);
	}
	.double-word::after {
		content: '2s';
		color: var(--s2-text);
	}
	.triple-word {
		background-color: var(--s3);
	}
	.triple-word::after {
		content: '3s';
		color: var(--s3-text);
	}
	.double-letter {
		background-color: var(--p2);
	}
	.double-letter::after {
		content: '2p';
		color: var(--p2-text);
	}
	.triple-letter {
		background-color: var(--p3);
	}
	.triple-letter::after {
		content: '3p';
		color: var(--p3-text);
	}

	.column-labels,
	.row-labels {
		position: absolute;
		display: flex;
		align-items: center;
		justify-content: center;
		text-align: center;
		color: var(--letter-dark-green);
		font-weight: bold;
		font-size: 0.8rem;
		opacity: 0.35;
		gap: 3px;
	}
	.column-labels div {
		width: var(--letter-size);
	}
	.column-labels {
		bottom: calc(100% + 2px);
	}
	.row-labels {
		right: calc(100% + 2px);
		flex-direction: column;
	}
	.row-labels div {
		height: var(--letter-size);
		line-height: var(--letter-size);
	}
</style>
