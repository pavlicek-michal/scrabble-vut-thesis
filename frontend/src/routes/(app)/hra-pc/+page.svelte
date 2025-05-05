<!-- 
	@file (app)/hra-pc/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Page for playing against AI in Scrabble game
	@details
		- This page is used for playing against AI in Scrabble game.
		- It contains the game board, rack, and game info.
		- It handles the game logic and communication with the server.
		- It also includes user interaction dialogs for various game actions.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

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
	import { goto, replaceState } from '$app/navigation';
	import { page } from '$app/stores';
	import GameOverDialog from '$lib/components/dialogs/GameOverDialog.svelte';
	import ChooseJokerLetterDialog from '$lib/components/dialogs/ChooseJokerLetterDialog.svelte';
	import profPicture from '$lib/images/llm.png';
	import { showToast } from '$lib/stores/toast.svelte.js';

	let { data } = $props();
	const gameId = data.gameId;
	const difficulty = data.gameDifficulty;

	let loading = $state(false);

	/**
	 * Checks if the given words are valid according to the server's dictionary.
	 * If they are not, it shows a toast message with the invalid words.
	 * @async
	 * @param {Array} words - Array of words to check
	 * @return {boolean} - True if all words are valid, false otherwise
	 */
	async function checkWordsValidity(words) {
		loading = true;
		try {
			const response = await fetch(import.meta.env.VITE_RUST_SERVER + '/dictionary', {
				method: 'POST',
				headers: {
					'Content-Type': 'application/json'
				},
				body: JSON.stringify({ words: words })
			});

			if (!response.ok) {
				throw new Error('Network response was not ok ' + response.statusText);
			}

			const data = await response.json();

			if (data.invalid_words.length !== 0) {
				showToast(
					`Následující slova nejsou platná: ${data.invalid_words.map((word) => word.toUpperCase()).join(', ')}`,
					{
						type: 'error',
						duration: 5000
					}
				);
				return false;
			}

			return true;
		} catch (error) {
			console.error('There was a problem with the fetch operation:', error);
			return false;
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		// if no game is loaded, then the server side code
		// requested the creation of new game on the backend
		// this sets the id in the url, so that upon refresh
		// the correct game info is loaded
		if (!$page.url.searchParams?.has('gameId')) {
			$page.url.searchParams.set('gameId', gameId);
			goto(`?${$page.url.searchParams.toString()}`, { replaceState: true });
		}
	});

	let won = $state(null);
	let gameOverDialogMessage = $state('');
	// variable to store whether any dialogs are open
	let openDialogs = $state({
		resign: false,
		skip: false,
		exchange: false,
		gameOver: false,
		chooseJokerLetter: false
	});

	// reset the underlying board on leaving
	// this caused issues if you started a new game
	// without reloading the page
	onDestroy(() => {
		createBoard();
	});

	// stores all tiles, whether in rack or on board
	let tiles = $state([]);

	// this function forces tiles refresh
	// used for reactivity triggers
	function updateTiles() {
		tiles = tiles.map((tile) => {
			return tile;
		});
	}

	// only placed tiles on board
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

	// if the game with this ID already existed, the server
	// sent some info. load this info into the gameInfo object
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
	// rack should be sent every time from the server.
	// this will reactively show up in the Rack component
	if (data.rack) {
		for (let i = 0; i < data.rack.length; i++) {
			tiles.push(new Tile(data?.rack[i], LETTER_VALUES[data?.rack[i]]));
		}
	}

	/**
	 * Adds a new tile to the tiles array.
	 * Used for example when playing a move:
	 * the placed tiles are removed from rack and new ones are generated
	 */
	function addNewTile(letter) {
		if (letter == '') return;
		let tile = new Tile(letter, LETTER_VALUES[letter]);
		if (letter == '*') {
			tile.isJoker = true;
		}
		tiles.push(tile);
	}

	/**
	 * used by a button on the rack to shuffle player's tiles randomly
	 */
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

	/**
	 * Updates the score for player one for the current round.
	 * @param {number} pointsRound - The points scored by player one in the current round.
	 */
	function updatePlayerOneScoreRound(pointsRound) {
		gameInfo.playerOne.pointsRound = pointsRound;
	}

	// Code logic for choosing a letter for joker tile
	let jokerLetterUpdate = $state(null);
	function toggleChooseJokerLetterDialog(updateLetter) {
		openDialogs.chooseJokerLetter = !openDialogs.chooseJokerLetter;
		jokerLetterUpdate = updateLetter;
	}
	function onLetterChosen(letter) {
		jokerLetterUpdate(letter);
	}

	/**
	 * Handles opening a dialog by its name
	 * @param dialogName - Name of the dialog to open
	 */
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

		updateTiles();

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

		// examine last 4 moves from history. If 4 in a row are passes, game is over
		if (gameInfo.moveHistory.length > 4) {
			let lastFourMoves = gameInfo.moveHistory.slice(-4);
			let allPasses = lastFourMoves.every((move) => move.moveType == 'PASS');
			if (allPasses) {
				gameInfo.yourTurn = false;
				gameInfo.playerOne.pointsRound = 0;
				gameInfo.playerTwo.pointsRound = 0;
				openDialogs.gameOver = true;

				// compare scores who won
				if (gameInfo.playerOne.points > gameInfo.playerTwo.points) {
					won = 'won';
					gameOverDialogMessage = `Získal jsi ${gameInfo.playerOne.points} bodů. Počítač získal ${gameInfo.playerTwo.points} bodů.`;
				} else if (gameInfo.playerOne.points < gameInfo.playerTwo.points) {
					won = 'lost';
					gameOverDialogMessage = `Získal jsi ${gameInfo.playerOne.points} bodů. Počítač získal ${gameInfo.playerTwo.points} bodů.`;
				} else {
					won = 'draw';
					gameOverDialogMessage = `Oba hráči získali ${gameInfo.playerOne.points} bodů.`;
				}
			}
		}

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

	/**
	 * Handles the resignation of the player
	 */
	async function resign() {
		document.title = 'Skrebl: Zahrej si Scrabble!';

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			moveType: 'RESIGN'
		});

		gameInfo.yourTurn = false;
		gameInfo.playerOne.pointsRound = 0;

		// display losing dialog
		gameOverDialogMessage = `Prohrál jsi!`;
		openDialogs.gameOver = true;
		won = 'lost';
	}

	let justPlacedTileIds = $state(new Set());
	/**
	 * Marks a tile as just placed. Used for enemy plays to
	 * highlight which tiles are new.
	 * @param {string} tileId - ID of the tile to mark
	 */
	function markAsJustPlaced(tileId) {
		justPlacedTileIds.add(tileId);
		justPlacedTileIds = justPlacedTileIds; // Trigger reactivity
	}
	/**
	 * Removes the placed flag from all tiles.
	 */
	function clearJustPlaced() {
		justPlacedTileIds = new Set();
	}

	/**
	 * Resets the "justPlaced" flag on all tiles
	 */
	function resetJustPlacedFlags() {
		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		tiles = [...tiles]; // Trigger Svelte reactivity

		clearJustPlaced();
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
				difficulty,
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

			gameInfo.playerOne.pointsRound = 0;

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
				markAsJustPlaced(tileInstance.id);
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
				markAsJustPlaced(tileInstance.id);
				tiles.push(tileInstance);
				jokers.push({ row: currRow, col: currCol });

				// Update letter bag
				gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace('*', '');
			}

			// Move to next position
			if (isHorizontal) {
				currCol++;
			} else {
				currRow++;
			}
		}
	}

	/**
	 * Switches two tiles in the tiles array. Used
	 * for manually moving tiles around in the rack.
	 * @param {Object} tile1 - First tile to switch
	 * @param {Object} tile2 - Second tile to switch
	 */
	function switchTwoTiles(tile1, tile2) {
		const index1 = tiles.findIndex((tile) => tile.id === tile1.id);
		const index2 = tiles.findIndex((tile) => tile.id === tile2.id);

		if (index1 !== -1 && index2 !== -1) {
			// Swap the tiles in the array
			const temp = tiles[index1];
			tiles[index1] = tiles[index2];
			tiles[index2] = temp;
		}

		updateTiles();
	}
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
		<ResignDialog bind:isOpen={openDialogs.resign} sendResign={resign} />
		<SkipDialog bind:isOpen={openDialogs.skip} sendSkip={sendPassToOpponent} />
		<ExchangeDialog
			bind:isOpen={openDialogs.exchange}
			tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
			sendExchange={sendExchangeToOpponent}
		/>
		<GameOverDialog
			bind:isOpen={openDialogs.gameOver}
			{won}
			message={gameOverDialogMessage}
			{gameId}
		/>
		<ChooseJokerLetterDialog bind:isOpen={openDialogs.chooseJokerLetter} {onLetterChosen} />
	</div>
{/if}

<main>
	<div class="game-container">
		<section class="gameplay-area">
			<GameBoard tiles={placedTiles} {updateTiles} {justPlacedTileIds} />
			<Rack
				tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
				{shuffleRackTiles}
				{switchTwoTiles}
				{updatePlayerOneScoreRound}
				{openDialog}
				yourTurn={gameInfo.yourTurn}
				{sendPlayToOpponent}
				{toggleChooseJokerLetterDialog}
				{updateTiles}
				{checkWordsValidity}
				{difficulty}
			/>
		</section>

		<GameInfo {gameInfo} />
	</div>
</main>

<style>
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
		padding-top: 20px;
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

	@media (max-width: 1200px) {
		main {
			padding-top: 90px;
		}
	}
	@media (max-width: 1000px) {
		main {
			padding-top: 50px;
		}
		.game-container {
			display: flex;
			flex-direction: column;
			margin-top: 40px;
		}
	}
</style>
