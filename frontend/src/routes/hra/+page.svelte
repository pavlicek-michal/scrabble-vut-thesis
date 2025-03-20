<script>
	import Dialog from '$lib/components/dialogs/Dialog.svelte';
	import ExchangeDialog from '$lib/components/dialogs/ExchangeDialog.svelte';
	import ResignDialog from '$lib/components/dialogs/ResignDialog.svelte';
	import SkipDialog from '$lib/components/dialogs/SkipDialog.svelte';
	import GameBoard from '$lib/components/GameBoard.svelte';
	import GameInfo from '$lib/components/GameInfo.svelte';
	import Rack from '$lib/components/Rack.svelte';
	import { LETTER_VALUES } from '$lib/game/scoreCalculation.js';
	import { onMount } from 'svelte';

	let { data } = $props();

	var dictionary = $state(null);
	onMount(() => {
		// TODO: Do this loading sometime when the user can't notice it
		const before = performance.memory.usedJSHeapSize / 1024 / 1024;
		const timeStart = performance.now();
		fetch('slovnik.dic')
			.then((response) => {
				if (!response.ok) {
					throw new Error('Network response was not ok ' + response.statusText);
				}
				return response.text();
			})
			.then((fileContent) => {
				dictionary = new Set(fileContent.split('\r\n').map((word) => word.trim().toUpperCase()));
				const timeEnd = performance.now();
				const after = performance.memory.usedJSHeapSize / 1024 / 1024;
				console.log('Memory used before:', before, 'MB');
				console.log('Memory used after:', after, 'MB');
				console.log('Time taken to load dictionary:', timeEnd - timeStart, 'ms');
			})
			.catch((error) => console.error('There was a problem with the fetch operation:', error));
	});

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
		getValue() {
			return this.value;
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

	let gameInfo = $state({
		playerOne: {
			name: 'VUT FIT',
			elo: 1234,
			score: 49,
			scoreRound: 0,
			timeRemaining: '42:38',
			profilePicture: 'https://www.designportal.cz/wp-content/uploads/2015/10/vut_brno_00.jpg'
		},
		playerTwo: {
			name: 'MUNI',
			elo: 1321,
			score: 10,
			scoreRound: 1,
			timeRemaining: '18:47',
			profilePicture:
				'https://muni.brandcloud.pro/storage/10488/previews/500x500/adb2bbe0228e8de4ad08e986bfdce8ed.webp'
		},
		letters: {
			remaining: 60,
			vowels: 20,
			consonants: 18
		},
		moveHistory: []
	});

	function updatePlayerOneScoreRound(scoreRound) {
		gameInfo.playerOne.scoreRound = scoreRound;
	}

	let openDialogs = $state({
		resign: false,
		skip: false,
		exchange: false
	});

	function openDialog(dialogName) {
		for (const dialog in openDialogs) {
			openDialogs[dialog] = false;
		}
		openDialogs[dialogName] = true;
	}
</script>

{#if Object.values(openDialogs).some((dialog) => dialog)}
	<aside
		id="dialogs"
		onclick={(e) => {
			if (e.target.id !== 'dialogs') {
				return;
			}
			for (const dialog in openDialogs) {
				openDialogs[dialog] = false;
			}
		}}
	>
		<ResignDialog bind:isOpen={openDialogs.resign} />
		<SkipDialog bind:isOpen={openDialogs.skip} />
		<ExchangeDialog bind:isOpen={openDialogs.exchange} />
	</aside>
{/if}

<main>
	<div class="game-container">
		<section class="gameplay-area">
			<GameBoard tiles={tiles.filter((tile) => tile.isPlaced())} />
			<Rack
				tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
				{addNewTile}
				{shuffleRackTiles}
				{dictionary}
				{updatePlayerOneScoreRound}
				{openDialog}
			/>
		</section>

		<GameInfo {gameInfo} />
	</div>
</main>

<style>
	:global(body) {
		overflow-y: hidden;
	}
	#dialogs {
		display: flex;
		justify-content: center;
		align-items: center;

		position: fixed;
		top: 0;
		left: 0;
		right: 0;
		bottom: 0;

		background-color: rgba(0, 0, 0, 0.5);

		z-index: 1000000;

		cursor: pointer;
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
