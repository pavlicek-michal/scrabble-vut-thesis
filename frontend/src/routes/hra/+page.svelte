<script>
	import GameBoard from '$lib/components/GameBoard.svelte';
	import GameInfo from '$lib/components/GameInfo.svelte';
	import Rack from '$lib/components/Rack.svelte';
	import { LETTER_VALUES } from '$lib/game/scoreCalculation.js';
	import { onMount } from 'svelte';

	let { data } = $props();

	class Tile {
		static idCounter = 0;
		static IN_RACK = 0;
		static ON_BOARD = 1;
		static PLACED = 2;

		constructor(letter, value) {
			this.id = Tile.idCounter++;
			this.letter = letter;
			this.value = value;
			this.row = null;
			this.col = null;
			this.status = Tile.IN_RACK;
		}

		place() {
			this.status = Tile.PLACED;
			tiles = [...tiles];
		}
		putOnBoard(row, col) {
			this.row = row;
			this.col = col;
			this.status = Tile.ON_BOARD;
			tiles = [...tiles];
		}
		putInRack() {
			this.row = null;
			this.col = null;
			this.status = Tile.IN_RACK;
			tiles = [...tiles];
		}

		isInRack() {
			return this.status === Tile.IN_RACK;
		}
		isOnBoard() {
			return this.status === Tile.ON_BOARD;
		}
		isPlaced() {
			return this.status === Tile.PLACED;
		}

		getPosition() {
			return { row: this.row, col: this.col };
		}
		getLetter() {
			return this.letter;
		}
	}

	let tiles = $state([]);

	for (let i = 0; i < 7; i++) {
		// random letter
		tiles.push(new Tile(data.randomLetters[i], LETTER_VALUES[data.randomLetters[i]]));
	}

	function addNewTile() {
		// generate random letter A-Z
		let randomLetter = String.fromCharCode(Math.floor(Math.random() * 26) + 65);
		tiles.push(new Tile(randomLetter, LETTER_VALUES[randomLetter]));
	}

	// Shuffle tiles array ()
	function shuffleRackTiles() {
		// Create a copy of the tiles array to avoid direct mutation
		const shuffledTiles = [...tiles];

		// Fisher-Yates shuffle algorithm
		for (let i = shuffledTiles.length - 1; i > 0; i--) {
			const j = Math.floor(Math.random() * (i + 1));
			[shuffledTiles[i], shuffledTiles[j]] = [shuffledTiles[j], shuffledTiles[i]];
		}

		// Update the tiles array with shuffled order
		tiles = shuffledTiles;
	}
</script>

<main>
	<div class="game-container">
		<section class="gameplay-area">
			<GameBoard tiles={tiles.filter((tile) => tile.isPlaced())} />
			<Rack
				tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
				{addNewTile}
				{shuffleRackTiles}
			/>
		</section>

		<GameInfo />
	</div>
</main>

<style>
	:global(body) {
		overflow-y: hidden;
	}

	main {
		background-color: var(--bg-color);
		padding-top: 5px;
		height: 100%;
		width: 100%;

		display: flex;
		align-items: center;
		justify-content: center;
	}

	.game-container {
		display: grid;
		grid-template-columns: auto auto;
		grid-auto-rows: 1fr;
		/* justify-content: center; */
		/* align-items: center; */
		gap: 25px;
	}

	.gameplay-area {
		align-self: flex-start;
	}
</style>
