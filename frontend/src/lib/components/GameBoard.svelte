<!-- 
	@file src/lib/components/GameBoard.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying the game board in a Scrabble-like game.
	@details Component with helpers for displaying the game board, including tile placement and special squares.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	// Component for displaying the game board in a Scrabble-like game

	import { MULTIPLIER_POSITIONS } from '$lib/game/scoreCalculation';
	import { draggingStore } from '$lib/stores/draggingStore.svelte.js';
	import Tile from './Tile.svelte';

	let { tiles, updateTiles, justPlacedTileIds } = $props();

	// Initialize board grid
	const boardGrid = Array.from({ length: 15 }, (_, x) =>
		Array.from({ length: 15 }, () => ({ letterElement: null }))
	);

	// Helper function for tile classes
	const getTileClasses = (x, y) => {
		const classes = ['tile'];
		if (x === 7 && y === 7) classes.push('center');
		if (MULTIPLIER_POSITIONS.doubleWord.some(([a, b]) => a === x && b === y))
			classes.push('double-word');
		if (MULTIPLIER_POSITIONS.tripleWord.some(([a, b]) => a === x && b === y))
			classes.push('triple-word');
		if (MULTIPLIER_POSITIONS.doubleLetter.some(([a, b]) => a === x && b === y))
			classes.push('double-letter');
		if (MULTIPLIER_POSITIONS.tripleLetter.some(([a, b]) => a === x && b === y))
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
					{#each tiles as tile (tile.id)}
						{#if parseInt(tile.getPosition().row) === parseInt(x) && parseInt(tile.getPosition().col) === parseInt(y)}
							<Tile
								letter={tile.getLetter()}
								placed={true}
								{tile}
								justPlaced={justPlacedTileIds?.has(tile.id)}
								{updateTiles}
							/>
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
	}
	.game-grid {
		display: grid;
		grid-template-columns: repeat(15, 1fr);
		justify-content: center;
		align-content: center;
		width: fit-content;
		position: relative;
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

	@media (max-width: 1470px) {
		.tile::after {
			font-size: 1.2rem;
		}
	}

	@media (max-width: 600px) {
		:root {
			--letter-size: 30px;
			--enlarged-letter-size: 44px;
		}
		.tile {
			border-left: 1px solid var(--bg-color);
			border-right: 0px solid var(--bg-color);
			border-top: 0px solid var(--bg-color);
			border-bottom: 1px solid var(--bg-color);
		}
		.tile::after {
			font-size: 1rem;
		}

		.column-labels,
		.row-labels {
			font-size: 0.5rem;
			gap: 1px;
		}
		.column-labels {
			bottom: calc(100% + 1px);
		}
		.row-labels {
			right: calc(100% - 2px);
		}
	}
	@media (max-width: 490px) {
		:root {
			--letter-size: 24px;
			--enlarged-letter-size: 34px;
		}
		.tile {
			border-left: 1px solid var(--bg-color);
			border-right: 0px solid var(--bg-color);
			border-top: 0px solid var(--bg-color);
			border-bottom: 1px solid var(--bg-color);
		}
		.tile::after {
			font-size: 1rem;
		}

		.column-labels,
		.row-labels {
			font-size: 0.5rem;
			gap: 1px;
		}
		.column-labels {
			bottom: calc(100% + 1px);
		}
		.row-labels {
			right: calc(100% - 2px);
		}
	}
	@media (max-width: 400px) {
		:root {
			--letter-size: 23px;
			--enlarged-letter-size: 34px;
		}
		.game-grid {
			align-self: center;
		}
		.tile {
			border-left: 1px solid var(--bg-color);
			border-right: 0px solid var(--bg-color);
			border-top: 0px solid var(--bg-color);
			border-bottom: 1px solid var(--bg-color);
		}
		.tile::after {
			font-size: 0.8rem;
		}

		.column-labels,
		.row-labels {
			font-size: 0.5rem;
			gap: 1px;
		}
		.column-labels {
			bottom: calc(100% + 1px);
		}
		.row-labels {
			right: calc(100% - 2px);
		}
	}
</style>
