<!-- 
	@file (app)/hra/+page.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Scrabble game page with WebSocket connection
	@details This file contains the main logic for the Scrabble game page,
			 including WebSocket connection, game state management, and UI components.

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
	import { goto } from '$app/navigation';
	import { page } from '$app/stores';
	import GameOverDialog from '$lib/components/dialogs/GameOverDialog.svelte';
	import ChooseJokerLetterDialog from '$lib/components/dialogs/ChooseJokerLetterDialog.svelte';
	import { showToast } from '$lib/stores/toast.svelte.js';

	let { data } = $props();

	let ws = $state(null);

	let won = $state(null);
	let gameOverDialogMessage = $state('');

	let loading = $state(false);
	/**
	 * Function to check the validity of words using the Rust server.
	 * @param words list of words to check
	 * @returns {boolean} true if all words are valid, false otherwise and shows a toast message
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
			console.log('Dictionary response:', data);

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

	// variables for WebSocket connection
	let reconnectAttempts = 0;
	const maxReconnectAttempts = 10;
	const reconnectDelay = 100;
	let reconnectTimer = null;

	// displaying browser notifications on opponent's turn
	let permissionStatus = $state(null);
	onMount(() => {
		permissionStatus = Notification.permission;
	});

	// function handling webSocket connection
	// and reconnection logic
	onMount(() => {
		connectWebSocket();

		// Clean up on unmount
		return () => {
			if (reconnectTimer) clearTimeout(reconnectTimer);
			if (ws) {
				ws.onclose = null; // Prevent reconnect on intentional close
				ws.close();
			}
		};
	});
	// function handling webSocket connection
	// and reconnection logic
	function connectWebSocket() {
		const wsServer = import.meta.env.VITE_WS_SERVER;
		const gameId = $page.url.searchParams.get('gameId');
		const userId = userStore.id;

		if (!gameId || !userId) {
			console.error('Missing gameId or userId for WebSocket connection');
			return;
		}

		try {
			ws = new WebSocket(`${wsServer}/ws/game/${gameId}/${userId}/`);

			ws.onopen = () => {
				console.log('WebSocket connection opened');
				reconnectAttempts = 0;
			};

			ws.onmessage = (event) => {
				try {
					const data = JSON.parse(event.data);
					handleWebSocketMessage(data);
				} catch (error) {
					console.error('Error parsing WebSocket message:', error);
				}
			};

			ws.onerror = (error) => {
				console.error('WebSocket error:', error);
			};

			ws.onclose = (event) => {
				console.log(
					`WebSocket closed with code ${event.code}${event.reason ? ': ' + event.reason : ''}`
				);

				// Don't reconnect if this was a normal closure or if component is unmounting
				if (event.code === 1000 || event.code === 1001) {
					console.log('Normal closure, not reconnecting');
					return;
				}

				// Implement exponential backoff for reconnection
				if (reconnectAttempts < maxReconnectAttempts) {
					const delay = Math.min(30000, reconnectDelay * Math.pow(1.5, reconnectAttempts));
					console.log(
						`Attempting to reconnect in ${delay}ms (attempt ${reconnectAttempts + 1}/${maxReconnectAttempts})`
					);

					reconnectTimer = setTimeout(() => {
						reconnectAttempts++;
						connectWebSocket();
					}, delay);
				} else {
					console.error(`Failed to reconnect after ${maxReconnectAttempts} attempts`);
				}
			};
		} catch (error) {
			console.error('Error creating WebSocket:', error);
			scheduleReconnect();
		}
	}

	function scheduleReconnect() {
		if (reconnectAttempts < maxReconnectAttempts) {
			const delay = Math.min(30000, reconnectDelay * Math.pow(1.5, reconnectAttempts));
			console.log(
				`Scheduling reconnect in ${delay}ms (attempt ${reconnectAttempts + 1}/${maxReconnectAttempts})`
			);

			reconnectTimer = setTimeout(() => {
				reconnectAttempts++;
				connectWebSocket();
			}, delay);
		} else {
			console.error(`Failed to reconnect after ${maxReconnectAttempts} attempts`);
		}
	}

	/**
	 * Function to handle incoming WebSocket messages.
	 * @param {Object} message - The message object received from the WebSocket.
	 */
	function handleWebSocketMessage(message) {
		switch (message.type) {
			case 'message':
				break;
			case 'your_turn':
				// only used on load who's turn it is
				gameInfo.yourTurn = true;
				document.title = 'Jsi na tahu!';
				requestAndShowNotification();
				break;
			case 'opponent_turn':
				// only used on load who's turn it is
				gameInfo.yourTurn = false;
				break;
			case 'opponent_passed':
				// opponent passed, show notification and update gameInfo

				document.title = 'Jsi na tahu!';
				requestAndShowNotification();

				gameInfo.playerOne.pointsRound = 0;
				gameInfo.playerTwo.pointsRound = 0;
				gameInfo.yourTurn = true;
				gameInfo.moveHistory.push({
					order: gameInfo.moveHistory.length + 1,
					player: data.opponentNickname,
					word: 'pass',
					points: 0,
					coords: '',
					moveType: 'PASS'
				});

				showToast(`${data.opponentNickname} přeskočil tah.`, { type: 'info', duration: 10000 });

				break;
			case 'exchanged_letters':
				// you exchanged letters, show notification and update gameInfo

				// message has rack, addnewtile to the rack
				for (let i = 0; i < message.new_letters.length; i++) {
					const letter = message.new_letters[i];
					addNewTile(letter);
				}

				// remove each new letter from gameInfo.letters.letterBag
				for (let i = 0; i < message.new_letters.length; i++) {
					const letter = message.new_letters[i];

					gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter, '');
				}

				showToast(`Dostal/a jsi nová písmena: ${message.new_letters}`, {
					type: 'info',
					duration: 10000
				});

				if (message.letter_bag) {
					gameInfo.letters.letterBag = message.letter_bag.split('').sort().join(' ');
				}
				gameInfo.playerOne.pointsRound = 0;

				break;
			case 'opponent_exchanged':
				// opponent exchanged letters, show notification and update gameInfo
				document.title = 'Jsi na tahu!';
				requestAndShowNotification();

				gameInfo.playerOne.pointsRound = 0;
				gameInfo.playerTwo.pointsRound = 0;
				gameInfo.yourTurn = true;
				gameInfo.moveHistory.push({
					order: gameInfo.moveHistory.length + 1,
					player: data.opponentNickname,
					word: 'exchange',
					points: 0,
					coords: '',
					moveType: 'EXCHANGE'
				});

				showToast(`${data.opponentNickname} vyměnil/a písmena.`, { type: 'info', duration: 10000 });
				break;
			case 'opponent_played':
				// opponent played a word, show notification, update
				// game info and add the tiles to the board

				document.title = 'Jsi na tahu!';
				requestAndShowNotification();

				gameInfo.playerOne.pointsRound = 0;

				console.log(message);
				for (let tile of message.played_tiles) {
					const position = { row: tile.position.row, col: tile.position.col };
					const letter = tile.letter;

					const tileInstance = createTile(
						letter,
						LETTER_VALUES[letter],
						position.row,
						position.col
					);
					if (tile.isJoker) {
						tileInstance.isJoker = true;
					}
					tiles.push(tileInstance);
					tileInstance.place();
					tileInstance.justPlaced = true;
					markAsJustPlaced(tileInstance.id);
					if (tile.isJoker) {
						setTile(position.row, position.col, letter.toLowerCase());
					} else {
						setTile(position.row, position.col, letter);
					}
				}

				gameInfo.playerTwo.points += message.points;
				gameInfo.playerTwo.pointsRound = message.points;
				gameInfo.moveHistory.push({
					order: gameInfo.moveHistory.length + 1,
					player: data.opponentNickname,
					word: message.word,
					points: message.points,
					coords:
						message.direction == 'horizontal'
							? parseInt(message.row) + 1 + String.fromCharCode(65 + parseInt(message.col))
							: String.fromCharCode(65 + parseInt(message.col)) + (parseInt(message.row) + 1),
					moveType: 'PLAY'
				});
				tiles = tiles;

				// for each letter in message.word, remove it from gameInfo.letters.letterBag
				let skipNext = false;
				for (let letter of message.word) {
					if (skipNext) {
						skipNext = false;
						continue;
					}
					if (letter == '(') {
						skipNext = true;
						continue;
					} else if (letter == ')') {
						continue;
					}

					if (letter == letter.toLowerCase()) {
						console.log(letter, 'šalalalal');
						gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace('*', '');
					} else {
						gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter, '');
					}
				}

				gameInfo.yourTurn = true;

				if (message.letter_bag) {
					gameInfo.letters.letterBag = message.letter_bag.split('').sort().join(' ');
				}

				showToast(
					`${data.opponentNickname} zahrál/a ${message.word.toUpperCase()} za ${message.points} bodů.`,
					{ type: 'info', duration: 10000 }
				);
				break;
			case 'rack_update':
				// after playing a move, these are the letters
				// you get in your rack. displays toast

				tiles = [...tiles.filter((tile) => tile)];
				// message has rack, addnewtile to the rack
				for (let i = 0; i < message.rack.length; i++) {
					const letter = message.rack[i];
					addNewTile(letter);
				}

				// remove each new letter from gameInfo.letters.letterBag
				for (let i = 0; i < message.rack.length; i++) {
					const letter = message.rack[i];
					gameInfo.letters.letterBag = gameInfo.letters.letterBag.replace(letter, '');
				}

				showToast(`Dostal/a jsi nová písmena: ${message.rack}`, {
					type: 'info',
					duration: 10000
				});

				if (message.letter_bag) {
					gameInfo.letters.letterBag = message.letter_bag.split('').sort().join(' ');
				}
				break;
			case 'game_over':
				// game is over, show notification and update gameInfo

				document.title = 'Skrebl: Zahrej si Scrabble!';
				gameInfo.yourTurn = false;

				openDialogs.gameOver = true;
				won =
					message.winner == userStore.nickname ? 'won' : message.winner == 'Draw' ? 'draw' : 'lost';
				gameOverDialogMessage = message.message;

				if (message.total_points_player) {
					gameInfo.playerOne.points = message.total_points_player;
				}
				if (message.total_points_opponent) {
					gameInfo.playerTwo.points = message.total_points_opponent;
				}

				break;
			default:
				console.error('Unknown message type:', message.type);
				showToast('Unknown message type: ' + message.type, {
					type: 'error',
					duration: 5000
				});
		}
	}

	onDestroy(() => {
		// close the WebSocket connection
		if (ws) {
			ws.close();
		}
		createBoard();
	});

	/**
	 * Function to send the played word to the opponent.
	 * @param words - List of words played by the player.
	 * @param points - Points scored for the played word.
	 * @param playedTiles - List of tiles played by the player.
	 * @param scrabbleNotation - Scrabble notation for the played word.
	 */
	function sendPlayToOpponent(words, points, playedTiles, scrabbleNotation) {
		document.title = 'Skrebl: Zahrej si Scrabble!';

		// try to trigger reactivity
		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		clearJustPlaced();
		tiles.map((tile) => tile);

		ws.send(
			JSON.stringify({
				type: 'play',
				words: words,
				points: points,
				playedTiles: playedTiles,
				playerId: userStore.id,
				scrabbleNotation: scrabbleNotation
			})
		);

		gameInfo.moveHistory.push({
			order: gameInfo.moveHistory.length + 1,
			player: userStore.nickname,
			word: scrabbleNotation.word,
			points: scrabbleNotation.points,
			coords:
				scrabbleNotation.direction == 'horizontal'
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
	}

	// all the tile instances, whether on board or in rack
	let tiles = $state([]);

	let justPlacedTileIds = $state(new Set());
	// just placed are tiles that opponent played in the last move
	// to highlight new tiles on the board
	function markAsJustPlaced(tileId) {
		justPlacedTileIds.add(tileId);
		justPlacedTileIds = justPlacedTileIds; // Trigger reactivity
	}
	function clearJustPlaced() {
		justPlacedTileIds = new Set();
	}

	// function to trigger reactivity
	function updateTiles() {
		tiles = tiles.map((tile) => {
			return tile;
		});
	}

	let placedTiles = $derived(tiles.filter((tile) => tile.isPlaced()));
	let gameInfo = $state({
		yourTurn: false,
		playerOne: {
			name: userStore.nickname ? userStore.nickname : 'Host',
			points: data.playerPoints,
			pointsRound: 0,
			timeRemaining: null,
			profilePicture: userStore.avatar
				? userStore.avatar
				: 'https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/User-avatar.svg/2048px-User-avatar.svg.png'
		},
		playerTwo: {
			name: data.opponentNickname,
			points: data.opponentPoints,
			pointsRound: 0,
			timeRemaining: null,
			profilePicture:
				'https://upload.wikimedia.org/wikipedia/commons/thumb/5/59/User-avatar.svg/2048px-User-avatar.svg.png'
		},
		letters: {
			letterBag: data.letterBag
		},
		moveHistory: []
	});

	// if the game is already in progress, load the game state
	// such as the board, tiles and move history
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
			let currRow = parseInt(move.row);
			let currCol = parseInt(move.col);
			const direction = move.direction;

			console.log(move);

			let historyMove = {
				order: order++,
				player: move.player_nickname,
				word: move.word,
				points: move.points,
				coords:
					move.direction == 'horizontal'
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
					if (direction == 'horizontal') {
						currCol++;
					} else {
						currRow++;
					}
					nextWasAlreadyPlaced = false;
				}
			}
		}
	}
	// rack is always loaded from the server
	if (data.rack) {
		for (let i = 0; i < data.rack.length; i++) {
			tiles.push(new Tile(data?.rack[i], LETTER_VALUES[data?.rack[i]]));
		}
	}

	/**
	 * Function to add a new tile to the tiles array. Used when
	 * a player played a move and got new tiles from the server.
	 * @param letter
	 */
	function addNewTile(letter) {
		if (letter == '') return;
		let tile = new Tile(letter, LETTER_VALUES[letter]);
		if (letter == '*') {
			tile.isJoker = true;
		}
		tiles.push(tile);
	}

	// Shuffle tiles array. used by a button next to the rack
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

	// Used to manually switch two tiles in the rack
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

	/**
	 * Function to send a request for a browser notification to be shown.
	 */
	async function requestAndShowNotification() {
		// Only works if Notifications API is supported
		if (!('Notification' in window)) {
			alert('Your browser does not support notifications');
			return;
		}

		// If permission not granted yet, request it
		if (permissionStatus !== 'granted') {
			const permission = await Notification.requestPermission();
			permissionStatus = permission;

			if (permission !== 'granted') {
				alert('Permission for notifications was denied');
				return;
			}
		}

		// Show a notification
		new Notification('Jsi na tahu!', {
			body: 'Protihráč právě hrál. Je čas na tvůj tah!',
			icon: '/favicon.png' // Use your own icon path
		});
	}

	function updatePlayerOneScoreRound(pointsRound) {
		gameInfo.playerOne.pointsRound = pointsRound;
	}

	let openDialogs = $state({
		resign: false,
		skip: false,
		exchange: false,
		gameOver: false,
		chooseJokerLetter: false
	});

	// functions for working with dialogs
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

	function sendResign() {
		ws.send(
			JSON.stringify({
				type: 'resign'
			})
		);
	}

	function sendSkip() {
		tiles.forEach((tile) => {
			tile.justPlaced = false;
		});
		clearJustPlaced();
		tiles = tiles;

		ws.send(
			JSON.stringify({
				type: 'skip',
				playerId: userStore.id
			})
		);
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
		clearJustPlaced();
		tiles = tiles;

		ws.send(
			JSON.stringify({
				type: 'exchange',
				playerId: userStore.id,
				exchangedLetters: chosenTiles
			})
		);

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
		<ResignDialog bind:isOpen={openDialogs.resign} {sendResign} />
		<SkipDialog bind:isOpen={openDialogs.skip} {sendSkip} />
		<ExchangeDialog
			bind:isOpen={openDialogs.exchange}
			tiles={tiles.filter((tile) => tile.isInRack() || tile.isOnBoard())}
			{sendExchange}
		/>
		<GameOverDialog
			bind:isOpen={openDialogs.gameOver}
			{won}
			message={gameOverDialogMessage}
			gameId={$page.url.searchParams.get('gameId')}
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
		:global(body) {
			overflow-y: auto;
		}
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
</style>
