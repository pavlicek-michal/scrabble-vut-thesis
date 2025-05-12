<!-- 
	@file (app)/analyza-hry/[slug]/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Game analysis page
	@details This file contains the game analysis page.
	 		 It displays the game board, the players' racks, and the game moves.
			 It also allows the user to navigate through the game moves and see the AI analysis of each move.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import AnalysisRack from '$lib/components/AnalysisRack.svelte';
	import AnalysisSidebar from '$lib/components/AnalysisSidebar.svelte';
	import GameBoard from '$lib/components/GameBoard.svelte';
	import Tile from '$lib/components/Tile.svelte';
	import { createTile } from '$lib/game/tile.js';
	import { userStore } from '$lib/stores/userStore.svelte.js';
	import { onMount } from 'svelte';

	let { data } = $props();

	let gameMoves = data.moves;
	let tiles = $state([]);
	let validMoves = $state([]);
	let currentMove = $state(0);
	let board = $state(Array.from({ length: 15 }, () => Array(15).fill('.')));
	let currentRack = $derived(gameMoves ? gameMoves[currentMove]?.current_rack : {});
	let turn = $state(false);
	let deepAnalysis = $state(false);

	// sets who had the first turn
	if (data.moves && data.moves[0]?.player_nickname == userStore.nickname) {
		turn = true;
	}

	let loadingMoves = $state(true);

	let chosenMove = $state(null);

	let playerOnePoints = $state(0);
	let playerTwoPoints = $state(0);
	let playerOnePointsIncrement = $state(0);
	let playerTwoPointsIncrement = $state(0);

	/**
	 * Upon getting to a move, this fetches the best moves from the
	 * AI Rust server and sets the valid moves to the response.
	 */
	function fetchMoves() {
		let rack = currentRack;
		loadingMoves = true;
		const currentMoveTemp = currentMove;

		if (!currentRack || currentRack.length == 0) {
			// convert rack to dict
			rack = {};
			for (const letter of data.opponentRack) {
				if (rack[letter]) {
					rack[letter]++;
				} else {
					rack[letter] = 1;
				}
			}
		}

		// count how many tiles on board
		let letterBag =
			'AAAAAÁÁBBCCCČDDDĎEEEEEÉÉĚĚFGHHHIIIIÍÍÍJJKKKLLLMMMNNNNNŇOOOOOOÓPPPRRRŘŘSSSSŠŠTTTTŤUUUÚŮVVVVXYYÝÝZZŽ**';

		for (const tile of tiles.filter((tile) => tile.isPlaced())) {
			if (tile.isJoker || tile.value == 0) {
				letterBag = letterBag.replace('*', '');
			} else {
				letterBag = letterBag.replace(tile.letter.toUpperCase(), '');
			}
		}

		if (letterBag.length <= 14) {
			letterBag = '';
		} else {
			// add enemy's tiles to the letter bag
			for (const letter in rack) {
				if (letter == '*') {
					continue;
				}
				for (let i = 0; i < rack[letter]; i++) {
					letterBag = letterBag.replace(letter.toUpperCase(), '');
				}
			}
		}

		const apiServer = import.meta.env.VITE_RUST_SERVER;
		fetch(apiServer + '/find_moves', {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json'
			},
			body: JSON.stringify({
				board: board,
				rack: rack,
				num_moves: 100,
				version: deepAnalysis ? 2 : 1,
				letter_bag: letterBag
			})
		})
			.then((response) => {
				if (!response.ok) {
					console.error('Error fetching data:', response.statusText);
					return;
				}
				return response.json();
			})
			.then((data) => {
				if (currentMoveTemp != currentMove) {
					// If the move has changed, don't update the moves
					return;
				}

				validMoves = data.valid_moves;
				loadingMoves = false;
			});
	}

	// on mount fetch moves for empty board
	onMount(() => {
		fetchMoves();
	});

	/**
	 * used by a button to go to the start of the game (turn 0)
	 */
	function goToStart() {
		setChosenMove(null);
		turn = gameMoves[0]?.player_nickname == userStore.nickname;
		// remove all tiles from the board
		tiles = [];
		board = Array.from({ length: 15 }, () => Array(15).fill('.'));

		// reset all point values
		playerOnePoints = 0;
		playerTwoPoints = 0;
		playerOnePointsIncrement = 0;
		playerTwoPointsIncrement = 0;

		if (currentMove > 0) {
			currentMove = 0;
			fetchMoves();
		}
	}

	/**
	 * used by a button to go to the end of the game (last turn)
	 */
	function goToEnd() {
		setChosenMove(null);
		console.log(gameMoves);
		turn = !(gameMoves[gameMoves.length - 1]?.player_nickname == userStore.nickname);
		tiles = [];
		board = Array.from({ length: 15 }, () => Array(15).fill('.'));

		if (currentMove < gameMoves.length) {
			currentMove = gameMoves.length;

			// Add all tiles to the board
			// it needs to go over all moves and add scores and tiles to the board
			for (const move of gameMoves) {
				if (move.move_type == 'PLAY') {
					let row = parseInt(move.row);
					let col = parseInt(move.col);
					let skipNext = false;
					for (const letter of move.word.replaceAll(')', '')) {
						if (letter == '(') {
							skipNext = true;
							continue;
						} else if (skipNext) {
							if (move.direction.toLowerCase() == 'horizontal') {
								col++;
							} else {
								row++;
							}
							skipNext = false;
							continue;
						}

						// places letters on the board
						board[row][col] = letter;
						const newTile = createTile(letter.toUpperCase(), 1, row, col);
						if (letter == letter.toLowerCase()) {
							newTile.isJoker = true;
						}
						newTile.place();
						tiles.push(newTile);

						if (move.direction.toLowerCase() == 'horizontal') {
							col++;
						} else {
							row++;
						}
					}

					// adds points to the player
					if (move.player_nickname == userStore.nickname) {
						playerOnePoints += move.points;
						playerOnePointsIncrement = move.points;
					} else {
						playerTwoPoints += move.points;
						playerTwoPointsIncrement = move.points;
					}
				}
			}

			// get moves from the server
			fetchMoves();
		}
	}

	/**
	 * used by a button to go back one turn
	 */
	function decrementCurrentMove() {
		// chosen move is a move that could've been played
		setChosenMove(null);

		// switch the turn
		turn = !turn;

		// Remove any temporary tiles
		tiles = tiles.filter((tile) => !tile.temp);

		if (currentMove > 0) {
			// Get the move we're going back from
			const nextMove = gameMoves[currentMove - 1];

			if (nextMove.player_nickname == userStore.nickname) {
				playerOnePoints -= nextMove.points;
				playerOnePointsIncrement = gameMoves[currentMove - 3]?.points || 0;
			} else {
				playerTwoPoints -= nextMove.points;
				playerTwoPointsIncrement = gameMoves[currentMove - 3]?.points || 0;
			}

			if (nextMove) {
				let row = parseInt(nextMove.row);
				let col = parseInt(nextMove.col);
				const word = nextMove.word;

				// Remove tiles placed in the next move
				tiles = tiles.filter((tile) => {
					let shouldKeep = true;
					let currentRow = row;
					let currentCol = col;

					// Check each position of the word
					let skipNext = false;
					for (let i = 0; i < word?.length; i++) {
						const letter = word[i];
						if (letter === ')') {
							continue;
						} else if (letter === '(') {
							skipNext = true;
							continue;
						}
						if (skipNext) {
							if (nextMove.direction.toLowerCase() === 'horizontal') {
								currentCol++;
							} else {
								currentRow++;
							}
							skipNext = false;
							continue;
						}

						if (parseInt(tile.row) === currentRow && parseInt(tile.col) === currentCol) {
							shouldKeep = false;
							// Clear the board position
							board[currentRow][currentCol] = '.';
						}

						if (nextMove.direction.toLowerCase() === 'horizontal') {
							currentCol++;
						} else {
							currentRow++;
						}
					}
					return shouldKeep;
				});
			}

			currentMove--;
			fetchMoves();
		}
	}

	/**
	 * used by a button to go to the next turn
	 * essentially the same as decrementCurrentMove
	 */
	function incrementCurrentMove() {
		setChosenMove(null);

		turn = !turn;

		tiles = tiles.filter((tile) => !tile.temp);

		if (currentMove < gameMoves.length) {
			let currentPlay = gameMoves[currentMove];
			if (currentPlay.move_type == 'PLAY') {
				if (currentPlay.player_nickname == userStore.nickname) {
					playerOnePoints += currentPlay.points;
					playerOnePointsIncrement = currentPlay.points;
				} else {
					playerTwoPoints += currentPlay.points;
					playerTwoPointsIncrement = currentPlay.points;
				}

				let row = parseInt(currentPlay.row);
				let col = parseInt(currentPlay.col);
				let skipNext = false;
				for (const letter of currentPlay.word.replaceAll(')', '')) {
					if (letter == '(') {
						skipNext = true;
						continue;
					}
					if (skipNext) {
						if (currentPlay.direction.toLowerCase() == 'horizontal') {
							col++;
						} else {
							row++;
						}
						skipNext = false;
						continue;
					}

					board[row][col] = letter;
					const newTile = createTile(letter.toUpperCase(), 1, row, col);
					if (letter == letter.toLowerCase()) {
						newTile.isJoker = true;
					}
					newTile.place();
					tiles.push(newTile);

					if (currentPlay.direction.toLowerCase() == 'horizontal') {
						col++;
					} else {
						row++;
					}
				}
				tiles = tiles;
			}

			currentMove++;

			fetchMoves();
		}
	}

	// used for triggering tiles reactivity
	function updateTiles() {
		tiles = tiles.map((tile) => {
			return tile;
		});
	}

	// function used upon clicking a candidate move in the sidebar
	// the word is placed on the board in blue as a potential move
	function tryWord(word, position, direction, points) {
		// remove all temp tiles
		tiles = tiles.filter((tile) => !tile.temp);

		if (turn) {
			playerOnePointsIncrement = points;
		} else {
			playerTwoPointsIncrement = points;
		}

		let currRow = direction.toLowerCase() == 'horizontal' ? position[0] : position[1];
		let currCol = direction.toLowerCase() == 'horizontal' ? position[1] : position[0];
		let skipNext = false;
		for (const letter of word) {
			if (letter == '(') {
				skipNext = true;
				continue;
			} else if (letter == ')') {
				skipNext = false;
				continue;
			} else if (skipNext) {
				if (direction.toLowerCase() == 'horizontal') {
					currCol++;
				} else {
					currRow++;
				}
				continue;
			}

			let newTile = createTile(letter.toUpperCase(), 1, currRow, currCol);
			newTile.temp = true;
			newTile.place();
			if (letter == letter.toLowerCase()) {
				newTile.isJoker = true;
			} else {
				newTile.isJoker = false;
			}
			tiles.push(newTile);

			if (direction.toLowerCase() == 'horizontal') {
				currCol++;
			} else {
				currRow++;
			}
		}

		updateTiles();
	}

	// function used to set the chosen move in the sidebar
	function setChosenMove(id) {
		if (chosenMove == id) {
			chosenMove = null;
			// remove all temp tiles
			tiles = tiles.filter((tile) => !tile.temp);
			return;
		}
		chosenMove = id;
	}
</script>

<main>
	<div class="game-container">
		<section class="gameplay-area">
			<AnalysisRack
				rack={data.moves && data?.moves[Math.floor(currentMove / 2) * 2 + 1]?.current_rack
					? data?.moves[Math.floor(currentMove / 2) * 2 + 1]?.current_rack
					: data.opponentRack}
				name={data.opponentNickname}
				pointsTotal={playerTwoPoints}
				pointsIncrement={playerTwoPointsIncrement}
				turn={!turn}
			/>

			<GameBoard tiles={tiles.filter((tile) => tile.isPlaced())} />

			<AnalysisRack
				rack={data.moves && data?.moves[Math.ceil(currentMove / 2) * 2]?.current_rack
					? data?.moves[Math.ceil(currentMove / 2) * 2]?.current_rack
					: data.rack}
				name={userStore.nickname}
				pointsTotal={playerOnePoints}
				pointsIncrement={playerOnePointsIncrement}
				{turn}
			/>
		</section>

		<AnalysisSidebar
			moves={validMoves}
			{goToStart}
			{decrementCurrentMove}
			{incrementCurrentMove}
			{goToEnd}
			{tryWord}
			{setChosenMove}
			{chosenMove}
			{currentMove}
			{gameMoves}
			loading={loadingMoves}
			bind:deepAnalysis
		/>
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

	@media (max-width: 1400px) {
		.game-container {
			grid-template-columns: auto;
			grid-template-rows: auto;
			max-width: 100%;
			gap: 10px;
		}
	}
	@media (max-width: 767px) {
		.game-container {
			grid-template-columns: 1fr;
			grid-template-rows: auto;
			max-width: 100%;
			gap: 10px; /* Reduced gap */
		}

		.gameplay-area {
			width: 100% !important;
			max-width: 100% !important;
			gap: 5px; /* Reduced gap */
			display: flex;
			flex-direction: column;
		}

		main {
			padding: 10px; /* Reduced padding */
			width: 100%;
			box-sizing: border-box;
		}
	}
</style>
