<!-- 
	@file src/lib/components/MiniBoard.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief MiniBoard component for displaying a simplified version of the Scrabble board used in game history.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { MULTIPLIER_POSITIONS } from '$lib/game/scoreCalculation';
	import { createTile } from '$lib/game/tile';

	// Props
	let { moves } = $props();

	console.log(moves);

	let tiles = $state([]);

	// Process moves to create the board
	const createBoardFromMoves = () => {
		for (const move of moves) {
			let currRow = parseInt(move.row);
			let currCol = parseInt(move.col);
			const direction = move.direction;

			console.log(move);

			if (move.word) {
				let word = move.word?.replaceAll(')', '');
				let nextWasAlreadyPlaced = false;
				for (const letter of word) {
					if (letter == '(') {
						nextWasAlreadyPlaced = true;
						continue;
					}
					if (letter == letter.toUpperCase()) {
						const tileInstance = createTile(letter, 0, currRow, currCol);
						tileInstance.place();
						tiles.push(tileInstance);
					} else if (!nextWasAlreadyPlaced && letter == letter.toLowerCase()) {
						// means this is joker
						const tileInstance = createTile(letter.toUpperCase(), 0, currRow, currCol);
						tileInstance.place();
						tileInstance.isJoker = true;
						tiles.push(tileInstance);
					}
					if (direction.toLowerCase() == 'horizontal') {
						currCol++;
					} else {
						currRow++;
					}
					nextWasAlreadyPlaced = false;
				}
			}
		}
	};

	// Call the function to create the board initially
	createBoardFromMoves();

	// Helper function for tile classes (simplified from main board)
	const getTileClasses = (x, y) => {
		const classes = ['mini-tile'];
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
</script>

<div class="mini-board">
	{#each { length: 15 } as _, x}
		{#each { length: 15 } as _, y}
			<div class={getTileClasses(x, y)}>
				{#if tiles.find((tile) => tile.row === x && tile.col === y)}
					<span
						class="mini-letter"
						class:has-letter={tiles.find((tile) => tile.row === x && tile.col === y).letter}
						class:joker={tiles.find((tile) => tile.row === x && tile.col === y).isJoker}
					>
						{tiles.find((tile) => tile.row === x && tile.col === y).letter}
					</span>
				{/if}
			</div>
		{/each}
	{/each}
</div>

<style>
	.mini-board {
		display: grid;
		grid-template-columns: repeat(15, 1fr);
		width: 100%;
		aspect-ratio: 1/1;
		border: 1px solid #ccc;
		background-color: var(--bg-color);
	}

	.mini-tile {
		width: 100%;
		height: 100%;
		border: 0.5px solid rgba(0, 0, 0, 0.1);
		position: relative;
		font-size: 0.4rem;
		display: flex;
		align-items: center;
		justify-content: center;
		background-color: var(--primary);
	}

	.mini-tile:has(.has-letter) {
		background-color: var(--letter-green);
	}

	.mini-letter {
		font-weight: bold;
		color: #fff;
		text-transform: uppercase;
		font-size: 12px;
		line-height: 1px;
	}

	.joker {
		color: red;
	}

	.center {
		background-color: var(--p3);
	}

	.double-word {
		background-color: var(--s2);
	}

	.triple-word {
		background-color: var(--s3);
	}

	.double-letter {
		background-color: var(--p2);
	}

	.triple-letter {
		background-color: var(--p3);
	}
</style>
