<script>
	import AnalysisRack from '$lib/components/AnalysisRack.svelte';
	import AnalysisSidebar from '$lib/components/AnalysisSidebar.svelte';
	import GameBoard from '$lib/components/GameBoard.svelte';
	import Tile from '$lib/components/Tile.svelte';
	import { createTile } from '$lib/game/tile.js';
	import { userStore } from '$lib/stores/userStore.svelte.js';
	import { onMount } from 'svelte';

	let { data } = $props();
	console.log(data);

	let gameMoves = data.moves;
	let tiles = $state([]);
	let validMoves = $state([]);
	let currentMove = $state(0);
	let board = $state(Array.from({ length: 15 }, () => Array(15).fill('.')));
	let currentRack = $derived(gameMoves[currentMove].current_rack);

	// once currentMove changes, update currentRack

	function fetchMoves() {
		fetch('http://127.0.0.1:8080/find_moves', {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json'
			},
			body: JSON.stringify({
				board: board,
				rack: currentRack
			})
		})
			.then((response) => {
				if (!response.ok) {
					console.error('Error fetching data:', response.statusText);
					return;
				}
				console.log('Response:', response);
				return response.json();
			})
			.then((data) => {
				validMoves = data.valid_moves;
				console.log('Valid moves:', validMoves);
			});
	}

	onMount(() => {
		fetchMoves();
	});

	function decrementCurrentMove() {
		tiles = tiles.filter((tile) => !tile.temp);

		if (currentMove > 0) {
			currentMove--;
			fetchMoves();
		}
	}

	function incrementCurrentMove() {
		tiles = tiles.filter((tile) => !tile.temp);

		if (currentMove < gameMoves.length - 1) {
			let currentPlay = gameMoves[currentMove];
			console.log(currentPlay);

			let row = parseInt(currentPlay.row);
			let col = parseInt(currentPlay.col);
			for (const letter of currentPlay.word) {
				if (letter == ')' || letter == '(') {
					continue;
				}

				board[row][col] = letter.toUpperCase();
				const newTile = createTile(letter.toUpperCase(), 1, row, col);
				newTile.place();
				tiles.push(newTile);

				if (currentPlay.direction == 'Horizontal') {
					col++;
				} else {
					row++;
				}
			}
			console.log(board);
			tiles = tiles;
			console.log(tiles);

			currentMove++;

			fetchMoves();
		}
	}

	function tryWord(word, position, direction) {
		// remove all temp tiles
		tiles = tiles.filter((tile) => !tile.temp);

		let currRow = direction == 'Horizontal' ? position[0] : position[1];
		let currCol = direction == 'Horizontal' ? position[1] : position[0];
		let skipNext = false;
		for (const letter of word) {
			if (letter == '(') {
				skipNext = true;
				continue;
			} else if (letter == ')') {
				skipNext = false;
				continue;
			} else if (skipNext || letter == letter.toLowerCase()) {
				if (direction == 'Horizontal') {
					currCol++;
				} else {
					currRow++;
				}
				continue;
			}

			const newTile = createTile(letter.toUpperCase(), 1, currRow, currCol);
			newTile.temp = true;
			newTile.place();
			tiles.push(newTile);

			if (direction == 'Horizontal') {
				currCol++;
			} else {
				currRow++;
			}
		}
	}
</script>

<main>
	<button onclick={tryWord}>TAET</button>
	<div class="game-container">
		<section class="gameplay-area">
			<AnalysisRack
				rack={data.moves && data?.moves[0]?.current_rack}
				name={data.opponentNickname}
			/>

			<GameBoard tiles={tiles.filter((tile) => tile.isPlaced())} />

			<AnalysisRack rack={data.moves && data?.moves[1]?.current_rack} name={userStore.nickname} />
			{currentMove}
		</section>

		<AnalysisSidebar moves={validMoves} {decrementCurrentMove} {incrementCurrentMove} {tryWord} />
	</div>
</main>

<style>
	* {
		color: #333;
	}

	main {
		background-color: var(--bg-color);

		display: flex;
		flex-direction: column;
		align-items: center;

		width: 100%;
	}

	.game-container {
		display: grid;
		grid-template-columns: auto auto;
		grid-auto-rows: 1fr;
		gap: 25px;
	}
</style>
