<script>
	import Dialog from '$lib/components/dialogs/Dialog.svelte';
	import ExchangeDialog from '$lib/components/dialogs/ExchangeDialog.svelte';
	import ResignDialog from '$lib/components/dialogs/ResignDialog.svelte';
	import SkipDialog from '$lib/components/dialogs/SkipDialog.svelte';
	import GameBoard from '$lib/components/GameBoard.svelte';
	import GameInfo from '$lib/components/GameInfo.svelte';
	import Rack from '$lib/components/Rack.svelte';
	import { LETTER_VALUES } from '$lib/game/scoreCalculation.js';
	import { onMount, onDestroy } from 'svelte';
	import { createTile, Tile } from '$lib/game/tile';
	import { userStore } from '$lib/stores/userStore.svelte';
	import { createBoard, jokers, setTile } from '$lib/game/tilePlacement.js';
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import GameOverDialog from '$lib/components/dialogs/GameOverDialog.svelte';
	import ChooseJokerLetterDialog from '$lib/components/dialogs/ChooseJokerLetterDialog.svelte';
	import profPicture from '$lib/images/llm.png';

	let { data } = $props();
	const gameId = data.gameId;

	let loading = $state(false);

	onMount(() => {
		document.addEventListener(
			'touchmove',
			function (e) {
				e.preventDefault();
			},
			{ passive: false }
		);

		// For iOS Safari specific issues
		document.addEventListener('gesturestart', function (e) {
			e.preventDefault();
		});
	});

	onMount(() => {
		if (!$page.url.searchParams?.has('gameId')) {
			$page.url.searchParams.set('gameId', gameId);
			goto(`?${$page.url.searchParams.toString()}`);
		}
	});

	let won = $state(null);
	let gameOverDialogMessage = $state('');
	let openDialogs = $state({
		resign: false,
		skip: false,
		exchange: false,
		gameOver: false,
		chooseJokerLetter: false
	});

	var dictionary = $state(null);
	onMount(() => {
		// TODO: Do this loading sometime when the user can't notice it
		fetch('combined.dic')
			.then((response) => {
				if (!response.ok) {
					throw new Error('Network response was not ok ' + response.statusText);
				}
				return response.text();
			})
			.then((fileContent) => {
				dictionary = new Set(fileContent.split('\n').map((word) => word.trim().toUpperCase()));
			})
			.catch((error) => console.error('There was a problem with the fetch operation:', error));
	});
	onDestroy(() => {
		createBoard();
	});

	let tiles = $state([]);
	let placedTiles = $derived(tiles.filter((tile) => tile.isPlaced()));
	let gameInfo = $state({
		yourTurn: true,
		playerOne: {
			name: userStore.nickname,
			points: Math.max(0, data.playerPoints),
			pointsRound: 0,
			timeRemaining: null,
			profilePicture: userStore.avatar
				? userStore.avatar
				: 'https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/User-avatar.svg/2048px-User-avatar.svg.png'
		},
		playerTwo: {
			name: 'Počítač',
			points: Math.max(0, data.opponentPoints),
			pointsRound: 0,
			timeRemaining: null,
			profilePicture: profPicture
		},
		letters: {
			letterBag: data.letterBag
		},
		moveHistory: []
	});

	if (gameInfo.moveHistory.length > 0) {
		if (gameInfo.moveHistory[gameInfo.moveHistory.length - 1].player == userStore.nickname) {
			gameInfo.playerOne.pointsRound = gameInfo.moveHistory[gameInfo.moveHistory.length - 1].points;
			gameInfo.playerTwo.pointsRound = 0;
		} else {
			gameInfo.playerTwo.pointsRound = gameInfo.moveHistory[gameInfo.moveHistory.length - 1].points;
			gameInfo.playerOne.pointsRound = 0;
		}
	}

	let order = 1;
	if (data && data.moves) {
		for (const move of data?.moves) {
			console.log(move);
			if (move.move_type == 'GAME_OVER') {
				let historyMove = {
					order: order++,
					player: move.player_nickname ? move.player_nickname : 'Počítač',
					moveType: move.move_type
				};
				gameInfo.moveHistory.push(historyMove);
				gameInfo.yourTurn = false;

				openDialogs.gameOver = true;
				won = move.player_nickname == userStore.nickname ? 'won' : 'lost';
				if (won == 'won') {
					gameOverDialogMessage = `Tato hra už skončila a vyhrál jsi!`;
				} else {
					gameOverDialogMessage = `Tato hra už skončila a prohrál jsi!`;
				}

				continue;
			} else if (move.move_type == 'PASS') {
				let historyMove = {
					order: order++,
					player: move.player_nickname ? move.player_nickname : 'Počítač',
					moveType: move.move_type
				};
				gameInfo.moveHistory.push(historyMove);
				gameInfo.yourTurn = true;
				continue;
			} else if (move.move_type == 'EXCHANGE') {
				let historyMove = {
					order: order++,
					player: move.player_nickname ? move.player_nickname : 'Počítač',
					moveType: move.move_type
				};
				gameInfo.moveHistory.push(historyMove);
				gameInfo.yourTurn = true;
				continue;
			}
			const direction = move.direction.toLowerCase();
			let currRow = parseInt(move.row);
			let currCol = parseInt(move.col);

			let historyMove = {
				order: order++,
				player: move.player_nickname ? move.player_nickname : 'Počítač',
				word: move.word,
				points: move.points,
				coords:
					move.direction.toLowerCase() == 'horizontal'
						? move.row + 1 + String.fromCharCode(65 + parseInt(move.col))
						: String.fromCharCode(65 + parseInt(move.col)) + (move.row + 1),
				moveType: move.move_type
			};
			gameInfo.moveHistory.push(historyMove);
			if (move.word) {
				let word = move.word?.replaceAll(')', '');
				let nextWasAlreadyPlaced = false;
				for (const letter of word) {
					if (letter == '(') {
						nextWasAlreadyPlaced = true;
						continue;
					}
					if (letter == letter.toUpperCase()) {
						const tileInstance = createTile(letter, LETTER_VALUES[letter], currRow, currCol);
						setTile(currRow, currCol, letter);
						tileInstance.place();
						tiles.push(tileInstance);
					} else if (!nextWasAlreadyPlaced && letter == letter.toLowerCase()) {
						// means this is joker
						const tileInstance = createTile(letter.toUpperCase(), 0, currRow, currCol);
						setTile(currRow, currCol, letter);
						tileInstance.place();
						tileInstance.isJoker = true;
						tiles.push(tileInstance);
						jokers.push({ row: currRow, col: currCol });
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
	}
	if (data.rack) {
		for (let i = 0; i < data.rack.length; i++) {
			tiles.push(new Tile(data?.rack[i], LETTER_VALUES[data?.rack[i]]));
		}
	}

	function addNewTile(letter) {
		if (letter == '') return;
		let tile = new Tile(letter, LETTER_VALUES[letter]);
		if (letter == '*') {
			tile.isJoker = true;
		}
		tiles.push(tile);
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

	function updatePlayerOneScoreRound(pointsRound) {
		gameInfo.playerOne.pointsRound = pointsRound;
	}

	let jokerLetterUpdate = $state(null);
	function toggleChooseJokerLetterDialog(updateLetter) {
		openDialogs.chooseJokerLetter = !openDialogs.chooseJokerLetter;
		jokerLetterUpdate = updateLetter;
	}
	function onLetterChosen(letter) {
		jokerLetterUpdate(letter);
	}

	function openDialog(dialogName) {
		for (const dialog in openDialogs) {
			openDialogs[dialog] = false;
		}
		openDialogs[dialogName] = true;
	}

	/**
	 * Handles sending a play move to the opponent and processes the response
	 * @param {Array} words - Words formed by the move
	 * @param {number} points - Points scored by the move
	 * @param {Array} playedTiles - Tiles placed on the board
	 * @param {Object} scrabbleNotation - Standardized notation of the move
	 */
	async function sendPlayToOpponent(words, points, playedTiles, scrabbleNotation) {
		document.title = 'Skrebl: Zahrej si Scrabble!';
		loading = true;

		// Reset "just placed" flags
		resetJustPlacedFlags();

		// Record player's move in history
		recordPlayerMove(scrabbleNotation, points);

		// Update game state for player's move
		updatePlayerGameState(points);

		// Send move to server and get response
		const responseData = await sendMoveToServer('play', {
			words,
			points,
			playedTiles,
			scrabbleNotation
		});

		// Process the server response
		await processServerResponse(responseData, playedTiles);

		loading = false;
	}

	/**
	 * Sends a pass move to the server (player skips turn)
	 */
	async function sendPassToOpponent() {
		document.title = 'Skrebl: Zahrej si Scrabble!';
		loading = true;

		// Record player's pass in history
		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			moveType: 'PASS'
		});

		// Update game state
		gameInfo.yourTurn = false;
		gameInfo.playerOne.pointsRound = 0;

		// Send move to server and get response
		const responseData = await sendMoveToServer('pass');

		// Process the server response
		await processServerResponse(responseData);

		loading = false;
	}

	/**
	 * Sends an exchange move to the server (player exchanges tiles)
	 * @param {String} tilesToExchange - Tiles to exchange with the bag
	 */
	async function sendExchangeToOpponent(tilesToExchange) {
		document.title = 'Skrebl: Zahrej si Scrabble!';
		loading = true;

		// Record player's exchange in history
		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			moveType: 'EXCHANGE',
			tiles: tilesToExchange
		});

		// Update game state
		gameInfo.yourTurn = false;
		gameInfo.playerOne.pointsRound = 0;

		// remove from rack
		for (let i = 0; i < tilesToExchange.length; i++) {
			const letter = tilesToExchange[i];

			for (let j = 0; j < tiles.length; j++) {
				// has to be in rack
				if (tiles[j].isInRack() && tiles[j].letter == letter) {
					tiles.splice(j, 1);
					break;
				}
			}
		}
		for (let i = 0; i < tilesToExchange.length; i++) {
			const letter = tilesToExchange[i];
			gameInfo.letters.letterBag += letter;
		}

		gameInfo.letters.letterBag = gameInfo.letters.letterBag.split('').sort().join(' ');

		// Send move to server and get response
		const responseData = await sendMoveToServer('exchange', { tilesToExchange });

		for (let i = 0; i < responseData.rack.length; i++) {
			const letter = responseData.rack[i];
			addNewTile(letter);
		}

		// remove each new letter from gameInfo.letters.letterBag
		for (let i = 0; i < responseData.rack.length; i++) {
			const letter = responseData.rack[i];
			gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter, '');
		}

		// Process the server response
		await processServerResponse(responseData, tilesToExchange);

		loading = false;
	}

	function sendResign() {
		goto('/');
	}

	/**
	 * Resets the "justPlaced" flag on all tiles
	 */
	function resetJustPlacedFlags() {
		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		tiles = [...tiles]; // Trigger Svelte reactivity
	}

	/**
	 * Records the player's move in the move history
	 * @param {Object} scrabbleNotation - Move notation
	 * @param {number} points - Points scored
	 */
	function recordPlayerMove(scrabbleNotation, points) {
		const isHorizontal = scrabbleNotation.direction.toLowerCase() === 'horizontal';
		const coords = isHorizontal
			? scrabbleNotation.coords.row +
				1 +
				String.fromCharCode(65 + parseInt(scrabbleNotation.coords.col))
			: String.fromCharCode(65 + parseInt(scrabbleNotation.coords.col)) +
				(scrabbleNotation.coords.row + 1);

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			word: scrabbleNotation.word,
			points: scrabbleNotation.points,
			coords: coords,
			moveType: 'PLAY'
		});
	}

	/**
	 * Updates game state after player's move
	 * @param {number} points - Points scored by player
	 */
	function updatePlayerGameState(points) {
		gameInfo.yourTurn = false;
		gameInfo.playerOne.points += points;
		gameInfo.playerOne.pointsRound = points;
		gameInfo.playerTwo.pointsRound = 0;
	}

	/**
	 * Creates and sends the API request to the server
	 * @param {string} moveType - Type of move (play, pass, exchange)
	 * @param {Object} moveData - Data specific to the move type
	 * @returns {Object} Server response data
	 */
	async function sendMoveToServer(moveType, moveData = {}) {
		try {
			const boardState = getBoardState();

			const requestBody = {
				gameId,
				move: {
					type: moveType,
					playerId: userStore.id,
					gameId,
					board: boardState,
					...moveData
				}
			};

			const response = await fetch(`${import.meta.env.VITE_API_SERVER}/send_move`, {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json'
				},
				credentials: 'include',
				body: JSON.stringify(requestBody)
			});

			if (!response.ok) {
				throw new Error('Network response was not ok ' + response.statusText);
			}

			const data = await response.json();
			if (data.error) {
				console.error('Error:', data.error);
				return null;
			}

			return data;
		} catch (error) {
			console.error('There was a problem with the fetch operation:', error);
			return null;
		}
	}

	/**
	 * Gets the current board state as a 2D array
	 * @returns {Array} 2D array representing the board
	 */
	function getBoardState() {
		return Array(15)
			.fill()
			.map((_, row) =>
				Array(15)
					.fill()
					.map((_, col) => {
						const tile = tiles.find((tile) => tile.row == row && tile.col == col);
						return tile ? tile.letter : '.';
					})
			);
	}

	/**
	 * Processes the server response based on its type
	 * @param {Object} responseData - Response from the server
	 * @param {Array} playedOrExchangedTiles - Tiles that were played or exchanged
	 */
	async function processServerResponse(responseData, playedOrExchangedTiles = []) {
		if (!responseData) return;

		// Update tile visuals and ensure reactivity
		tiles = [...tiles.reverse()];

		if (responseData.type === 'game_over') {
			handleGameOver(responseData);
		} else if (responseData.move_type === 'PASS') {
			handleOpponentPass();
		} else {
			handleOpponentPlay(responseData, playedOrExchangedTiles);
		}
	}

	/**
	 * Handles game over state
	 * @param {Object} responseData - Game over data from server
	 */
	function handleGameOver(responseData) {
		const { winner, total_points_player, total_points_pc, rack, direction } = responseData;

		// Set game outcome
		won = winner === userStore.nickname ? 'won' : winner === 'Draw' ? 'draw' : 'lost';

		// Update game state
		gameInfo.playerOne.points = Math.max(0, total_points_player);
		gameInfo.playerTwo.points = Math.max(0, total_points_pc);
		gameInfo.letters.letterBag = '';
		gameInfo.yourTurn = false;
		gameInfo.playerOne.pointsRound = 0;
		gameInfo.playerTwo.pointsRound = 0;

		resetJustPlacedFlags();

		// If opponent made a final move, add it to the board
		if (direction) {
			placeOpponentWord(
				responseData.word,
				parseInt(responseData.row),
				parseInt(responseData.col),
				responseData.direction,
				responseData.joker_positions
			);

			// Add the PC played move to history
			addOpponentMoveToHistory(
				responseData.word,
				responseData.points,
				responseData.row,
				responseData.col,
				responseData.direction,
				'PLAY'
			);
		}

		// Set appropriate game over message
		if (won === 'won') {
			gameOverDialogMessage = `Vyhrál jsi! Získal jsi ${total_points_player} bodů. Počítač získal ${total_points_pc} bodů.`;
		} else if (won === 'lost') {
			gameOverDialogMessage = `Prohrál jsi! Získal jsi ${total_points_player} bodů. Počítač získal ${total_points_pc} bodů.`;
		} else {
			gameOverDialogMessage = `Remíza! Oba hráči získali ${total_points_player} bodů.`;
		}

		// Show game over dialog
		openDialogs.gameOver = true;

		// Add game_over to history
		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: 'Počítač',
			moveType: 'GAME_OVER'
		});
	}

	/**
	 * Handles opponent passing their turn
	 */
	function handleOpponentPass() {
		gameInfo.playerTwo.pointsRound = 0;
		gameInfo.playerOne.pointsRound = 0;
		gameInfo.yourTurn = true;

		// Add pass to history
		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: 'Počítač',
			moveType: 'PASS'
		});
	}

	/**
	 * Handles opponent making a play
	 * @param {Object} responseData - Response data from server
	 * @param {Array} playedOrExchangedTiles - Tiles that were played or exchanged by the player
	 */
	function handleOpponentPlay(responseData, playedOrExchangedTiles) {
		const {
			points: pointsPC,
			word: wordPC,
			joker_positions: jokerPositionsPC,
			row: rowPC,
			col: colPC,
			direction: directionPC,
			rack: newRack
		} = responseData;

		// Add new tiles to player's rack
		if (Array.isArray(playedOrExchangedTiles) && newRack) {
			addNewTilesToRack(newRack);
		}

		// Update game state
		gameInfo.playerTwo.points += pointsPC;
		gameInfo.playerTwo.pointsRound = pointsPC;
		gameInfo.yourTurn = true;

		// Add move to history
		addOpponentMoveToHistory(wordPC, pointsPC, rowPC, colPC, directionPC, 'PLAY');

		// Place opponent's word on the board
		placeOpponentWord(wordPC, parseInt(rowPC), parseInt(colPC), directionPC, jokerPositionsPC);
	}

	/**
	 * Adds opponent's move to the move history
	 * @param {string} word - Word played
	 * @param {number} points - Points scored
	 * @param {number} row - Starting row
	 * @param {number} col - Starting column
	 * @param {string} direction - Direction of play
	 * @param {string} moveType - Type of move
	 */
	function addOpponentMoveToHistory(word, points, row, col, direction, moveType) {
		const isHorizontal = direction.toLowerCase() === 'horizontal';
		const coords = isHorizontal
			? row + 1 + String.fromCharCode(65 + parseInt(col))
			: String.fromCharCode(65 + parseInt(col)) + (row + 1);

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: 'Počítač',
			word,
			points,
			coords,
			moveType
		});
	}

	/**
	 * Adds new tiles to the player's rack
	 * @param {string} newRack - New tiles to add
	 */
	function addNewTilesToRack(newRack) {
		for (let i = 0; i < newRack.length; i++) {
			const letter = newRack[i];
			if (letter === '*') {
				addNewTile(letter);
			} else {
				addNewTile(letter.toUpperCase());
			}
		}
	}

	/**
	 * Places opponent's word on the game board
	 * @param {string} word - Word to place
	 * @param {number} startRow - Starting row
	 * @param {number} startCol - Starting column
	 * @param {string} direction - Direction of play
	 * @param {Array} jokerPositions - Positions of joker tiles
	 */
	function placeOpponentWord(word, startRow, startCol, direction, jokerPositions) {
		let currRow = startRow;
		let currCol = startCol;
		const isHorizontal = direction.toLowerCase() === 'horizontal';

		let nextWasAlreadyPlaced = false;
		for (const letter of word) {
			if (nextWasAlreadyPlaced) {
				nextWasAlreadyPlaced = false;
			} else if (letter === ')') {
				nextWasAlreadyPlaced = false;
				continue;
			} else if (letter === '(') {
				nextWasAlreadyPlaced = true;
				continue;
			} else if (letter === letter.toUpperCase()) {
				const tileInstance = createTile(letter, LETTER_VALUES[letter], currRow, currCol);
				setTile(currRow, currCol, letter);
				tileInstance.place();
				tileInstance.justPlaced = true;
				tiles.push(tileInstance);

				// Update letter bag
				gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter, '');
			} else if (letter === letter.toLowerCase()) {
				// Joker tile
				const tileInstance = createTile(letter.toUpperCase(), 0, currRow, currCol);
				setTile(currRow, currCol, letter);
				tileInstance.place();
				tileInstance.isJoker = true;
				tileInstance.justPlaced = true;
				tiles.push(tileInstance);
				jokers.push({ row: currRow, col: currCol });

				// Update letter bag
				gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter.toUpperCase(), '');
			}

			// Move to next position
			if (isHorizontal) {
				currCol++;
			} else {
				currRow++;
			}
		}
	}

	/* async function sendPlayToOpponent(words, points, playedTiles, scrabbleNotation) {
		document.title = 'Skrebl: Zahrej si Scrabble!';
		loading = true;

		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		tiles.map((tile) => tile);

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			word: scrabbleNotation.word,
			points: scrabbleNotation.points,
			coords:
				scrabbleNotation.direction.toLowerCase() == 'horizontal'
					? scrabbleNotation.coords.row +
						1 +
						String.fromCharCode(65 + parseInt(scrabbleNotation.coords.col))
					: String.fromCharCode(65 + parseInt(scrabbleNotation.coords.col)) +
						(scrabbleNotation.coords.row + 1)
		});
		gameInfo.yourTurn = false;
		gameInfo.playerOne.points += points;
		gameInfo.playerOne.pointsRound = points;
		gameInfo.playerTwo.pointsRound = 0;

		let responseData = null;
		const response = await fetch(import.meta.env.VITE_API_SERVER + '/send_move', {
			method: 'POST',
			headers: {
				'Content-Type': 'application/json'
			},
			credentials: 'include',
			body: JSON.stringify({
				gameId: gameId,
				move: {
					type: 'play',
					words: words,
					points: points,
					playedTiles: playedTiles,
					playerId: userStore.id,
					scrabbleNotation: scrabbleNotation,
					gameId: gameId,
					board: Array(15)
						.fill()
						.map((_, row) =>
							Array(15)
								.fill()
								.map((_, col) => {
									const tile = tiles.find((tile) => tile.row == row && tile.col == col);
									if (tile) {
										return tile.letter;
									} else {
										return '.';
									}
								})
						)
				}
			})
		})
			.then((response) => {
				if (!response.ok) {
					throw new Error('Network response was not ok ' + response.statusText);
				}
				return response.json();
			})
			.then((data) => {
				if (data.error) {
					console.error('Error:', data.error);
					return;
				}

				responseData = data;
			})
			.catch((error) => console.error('There was a problem with the fetch operation:', error))
			.finally(() => {
				loading = false;
			});

		tiles = tiles;
		tiles.map((tile) => tile);
		tiles = tiles.reverse();

		if (responseData.type == 'game_over') {
			const winner = responseData.winner;
			const totalPointsPlayer = responseData.total_points_player;
			const totalPointsPC = responseData.total_points_pc;
			const rack = responseData.rack;

			won = winner == userStore.nickname ? 'won' : winner == 'Draw' ? 'draw' : 'lost';

			gameInfo.playerOne.points = totalPointsPlayer;
			gameInfo.playerTwo.points = totalPointsPC;
			gameInfo.letters.letterBag = '';

			tiles.forEach((tile) => {
				tile.justPlaced = false;
			});
			tiles.map((tile) => tile);

			if (responseData.direction) {
				// add computer move to board
				let currRow = parseInt(responseData.row);
				let currCol = parseInt(responseData.col);
				const direction = responseData.direction.toLowerCase();
				const jokerPositions = responseData.joker_positions;

				let nextWasAlreadyPlaced = false;
				for (const letter of responseData.word) {
					if (nextWasAlreadyPlaced) {
						nextWasAlreadyPlaced = false;
					} else if (letter == ')') {
						nextWasAlreadyPlaced = false;
						continue;
					} else if (letter == '(') {
						nextWasAlreadyPlaced = true;
						continue;
					} else if (letter == letter.toUpperCase()) {
						const tileInstance = createTile(letter, LETTER_VALUES[letter], currRow, currCol);
						setTile(currRow, currCol, letter);
						tileInstance.place();
						tileInstance.justPlaced = true;
						tiles.push(tileInstance);
					} else if (letter == letter.toLowerCase()) {
						// means this is joker
						const tileInstance = createTile(letter.toUpperCase(), 0, currRow, currCol);
						setTile(currRow, currCol, letter);
						tileInstance.place();
						tileInstance.isJoker = true;
						tileInstance.justPlaced = true;
						tiles.push(tileInstance);
						jokers.push({ row: currRow, col: currCol });
					}

					if (direction == 'horizontal') {
						currCol++;
					} else {
						currRow++;
					}
				}

				// add the PC played move to history
				gameInfo.moveHistory.push({
					order: gameInfo.moveHistory.length + 1,
					player: 'Počítač',
					word: responseData.word,
					points: responseData.points,
					coords:
						responseData.direction.toLowerCase() == 'horizontal'
							? responseData.row + 1 + String.fromCharCode(65 + parseInt(responseData.col))
							: String.fromCharCode(65 + parseInt(responseData.col)) + (responseData.row + 1),
					moveType: 'PLAY'
				});
			}

			gameInfo.playerOne.pointsRound = 0;
			gameInfo.playerTwo.pointsRound = 0;
			gameInfo.yourTurn = false;
			if (won == 'won') {
				gameOverDialogMessage = `Vyhrál jsi! Získal jsi ${totalPointsPlayer} bodů. Počítač získal ${totalPointsPC} bodů.`;
			} else if (won == 'lost') {
				gameOverDialogMessage = `Prohrál jsi! Získal jsi ${totalPointsPlayer} bodů. Počítač získal ${totalPointsPC} bodů.`;
			} else {
				gameOverDialogMessage = `Remíza! Oba hráči získali ${totalPointsPlayer} bodů.`;
			}

			openDialogs.gameOver = true;

			// add game_over to history
			gameInfo.moveHistory.push({
				order: gameInfo.moveHistory.length + 1,
				player: 'Počítač',
				moveType: 'GAME_OVER'
			});

			return;
		} else if (responseData.move_type == 'PASS') {
			gameInfo.playerTwo.pointsRound = 0;
			gameInfo.playerOne.pointsRound = 0;
			gameInfo.yourTurn = true;
			gameInfo.moveHistory.push({
				order: gameInfo.moveHistory.length + 1,
				player: 'Počítač',
				moveType: 'PASS'
			});

			return;
		}

		const pointsPC = responseData.points;
		const wordPC = responseData.word;
		const jokerPositionsPC = responseData.joker_positions;
		const rowPC = responseData.row;
		const colPC = responseData.col;
		const directionPC = responseData.direction;
		const newRack = responseData.rack;

		// add to Rack
		for (let i = 0; i < newRack.length; i++) {
			const letter = newRack[i];
			if (letter == '*') {
				addNewTile(letter);
			} else {
				addNewTile(letter.toUpperCase());
			}
		}

		gameInfo.playerTwo.points += pointsPC;
		gameInfo.playerTwo.pointsRound = pointsPC;
		gameInfo.yourTurn = true;
		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: 'Počítač',
			word: wordPC,
			points: pointsPC,
			coords:
				directionPC.toLowerCase() == 'horizontal'
					? rowPC + 1 + String.fromCharCode(65 + parseInt(colPC))
					: String.fromCharCode(65 + parseInt(colPC)) + (rowPC + 1),
			moveType: 'PLAY'
		});

		// add tiles on board
		let currRow = parseInt(rowPC);
		let currCol = parseInt(colPC);

		let nextWasAlreadyPlaced = false;
		for (const letter of wordPC) {
			if (nextWasAlreadyPlaced) {
				nextWasAlreadyPlaced = false;
			} else if (letter == ')') {
				nextWasAlreadyPlaced = false;
				continue;
			} else if (letter == '(') {
				nextWasAlreadyPlaced = true;
				continue;
			} else if (letter == letter.toUpperCase()) {
				const tileInstance = createTile(letter, LETTER_VALUES[letter], currRow, currCol);
				setTile(currRow, currCol, letter);
				tileInstance.place();
				tileInstance.justPlaced = true;
				tiles.push(tileInstance);

				gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter, '');
			} else if (letter == letter.toLowerCase()) {
				// means this is joker
				const tileInstance = createTile(letter.toUpperCase(), 0, currRow, currCol);
				setTile(currRow, currCol, letter);
				tileInstance.place();
				tileInstance.isJoker = true;
				tileInstance.justPlaced = true;
				tiles.push(tileInstance);
				jokers.push({ row: currRow, col: currCol });
				gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter.toUpperCase(), '');
			}

			if (directionPC.toLowerCase() == 'horizontal') {
				currCol++;
			} else {
				currRow++;
			}
		}
	} */

	/* function sendSkip() {
		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		tiles = tiles;

		gameInfo.yourTurn = false;
		gameInfo.playerOne.pointsRound = 0;
		gameInfo.playerTwo.pointsRound = 0;

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			word: 'pass',
			points: 0,
			coords: '',
			moveType: 'PASS'
		});
	}

	function sendExchange(chosenTiles) {
		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		tiles = tiles;

		// remove the letters from rack
		for (let i = 0; i < chosenTiles.length; i++) {
			const letter = chosenTiles[i];

			for (let j = 0; j < tiles.length; j++) {
				// has to be in rack
				if (tiles[j].isInRack() && tiles[j].letter == letter) {
					tiles.splice(j, 1);
					break;
				}
			}
		}
		// add the letters to letter bag
		for (let i = 0; i < chosenTiles.length; i++) {
			const letter = chosenTiles[i];
			gameInfo.letters.letterBag += letter;
		}
		// sort letterBag
		gameInfo.letters.letterBag = gameInfo.letters.letterBag.split('').sort().join(' ');

		gameInfo.yourTurn = false;
		gameInfo.playerOne.pointsRound = 0;
		gameInfo.playerTwo.pointsRound = 0;

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			word: 'exchange',
			points: 0,
			coords: '',
			moveType: 'EXCHANGE'
		});
	} */
</script>

{#if loading}
	<div class="overlay">
		<div class="loading-spinner">
			<div class="spinner"></div>
			<p>Čekání na tah počítače...</p>
		</div>
	</div>
{/if}

{#if Object.values(openDialogs).some((dialog) => dialog)}
	<!-- svelte-ignore a11y_no_static_element_interactions -->
	<div
		id="dialogs"
		onkeydown={(e) => {
			if (e.key === 'Escape') {
				for (const dialog in openDialogs) {
					openDialogs[dialog] = false;
				}
			}
		}}
		onclick={(e) => {
			if (e.target.id !== 'dialogs') {
				return;
			}
			for (const dialog in openDialogs) {
				openDialogs[dialog] = false;
			}
		}}
	>
		<ResignDialog bind:isOpen={openDialogs.resign} {sendResign} />
		<SkipDialog bind:isOpen={openDialogs.skip} sendSkip={sendPassToOpponent} />
		<ExchangeDialog
			bind:isOpen={openDialogs.exchange}
			tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
			sendExchange={sendExchangeToOpponent}
		/>
		<GameOverDialog bind:isOpen={openDialogs.gameOver} {won} message={gameOverDialogMessage} />
		<ChooseJokerLetterDialog bind:isOpen={openDialogs.chooseJokerLetter} {onLetterChosen} />
	</div>
{/if}

<main>
	<div class="game-container">
		<section class="gameplay-area">
			<GameBoard tiles={placedTiles} />
			<Rack
				tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
				{shuffleRackTiles}
				{dictionary}
				{updatePlayerOneScoreRound}
				{openDialog}
				yourTurn={gameInfo.yourTurn}
				{sendPlayToOpponent}
				{toggleChooseJokerLetterDialog}
			/>
		</section>

		<GameInfo {gameInfo} />
	</div>
</main>

<style>
	:global(body) {
		overflow-y: auto;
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

		display: flex;
		flex-direction: column;
		gap: 20px;
	}

	/* Loading overlay styles */
	.overlay {
		position: fixed;
		top: 0;
		left: 0;
		width: 100%;
		height: 100%;
		background-color: rgba(0, 0, 0, 0.5);
		display: flex;
		justify-content: center;
		align-items: center;
		z-index: 1000;

		color: #fff;
	}

	.loading-spinner {
		background-color: var(--letter-green);
		padding: 50px;
		border-radius: 8px;
		text-align: center;
		box-shadow: 0 4px 12px rgba(0, 0, 0, 0.2);
	}

	.spinner {
		border: 4px solid #f3f3f3;
		border-top: 4px solid var(--letter-green);
		border-radius: 50%;
		width: 40px;
		height: 40px;
		margin: 0 auto 15px auto;
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		0% {
			transform: rotate(0deg);
		}
		100% {
			transform: rotate(360deg);
		}
	}

	@media (max-width: 1000px) {
		.game-container {
			display: flex;
			flex-direction: column;
			margin-top: 20px;
		}
		:global(body) {
			overflow-y: auto;
		}
	}
</style>
