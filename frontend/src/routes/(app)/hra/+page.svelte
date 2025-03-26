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
	import { Tile } from '$lib/game/tile';
	import { userStore } from '$lib/stores/userStore.svelte';

	let { data } = $props();

	var dictionary = $state(null);
	let ws = $state(null);
	onMount(() => {
		ws = new WebSocket(`ws://127.0.0.1:8000/ws/game/${data.gameId}/${userStore.id}`);
		ws.onopen = () => {
			console.log('WebSocket connection opened');
		};
		ws.onmessage = (event) => {
			const data = JSON.parse(event.data);

			handleWebSocketMessage(data);
		};
		ws.onerror = (e) => {
			console.error('WebSocket error:', e);
		};
	});

	/*
		Types:
			* message
			* your_turn
			* opponent_turn
			* rack_update
	*/
	function handleWebSocketMessage(message) {
		console.log('Received message:', message);
		switch (message.type) {
			case 'message':
				// gameInfo.moveHistory.push(message.data);
				break;
			case 'your_turn':
				gameInfo.yourTurn = true;
				break;
			case 'opponent_turn':
				gameInfo.yourTurn = false;
				break;
			case 'opponent_played':
				console.log('Opponent played:', message);
				gameInfo.yourTurn = true;
				break;
			case 'rack_update':
				console.log('Rack update:', message);
				// message has rack, addnewtile to the rack
				for (let i = 0; i < message.rack.length; i++) {
					const letter = message.rack[i];
					addNewTile(letter);
				}
				break;
			default:
				console.error('Unknown message type:', message.type);
		}
	}

	onMount(() => {
		// TODO: Do this loading sometime when the user can't notice it
		fetch('slovnik.dic')
			.then((response) => {
				if (!response.ok) {
					throw new Error('Network response was not ok ' + response.statusText);
				}
				return response.text();
			})
			.then((fileContent) => {
				dictionary = new Set(fileContent.split('\r\n').map((word) => word.trim().toUpperCase()));
			})
			.catch((error) => console.error('There was a problem with the fetch operation:', error));
	});
	onDestroy(() => {
		// close the WebSocket connection
		if (ws) {
			ws.close();
		}
	});

	function sendPlayToOpponent(words, points, mainWord, playedTiles) {
		ws.send(
			JSON.stringify({
				type: 'play',
				words: words,
				points: points,
				mainWord: mainWord,
				playedTiles: playedTiles,
				playerId: userStore.id
			})
		);

		gameInfo.yourTurn = false;
	}

	let tiles = $state([]);

	for (let i = 0; i < 7; i++) {
		// random letter
		if (data.rack) {
			tiles.push(new Tile(data?.rack[i], LETTER_VALUES[data?.rack[i]]));
		}
	}

	function addNewTile(letter) {
		tiles.push(new Tile(letter, LETTER_VALUES[letter]));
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
		yourTurn: false,
		playerOne: {
			name: userStore.nickname ? userStore.nickname : 'Host',
			elo: 1234,
			score: 0,
			scoreRound: 0,
			timeRemaining: null,
			profilePicture: 'https://www.designportal.cz/wp-content/uploads/2015/10/vut_brno_00.jpg'
		},
		playerTwo: {
			name: 'MUNI',
			elo: 1321,
			score: 0,
			scoreRound: 0,
			timeRemaining: null,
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
				{shuffleRackTiles}
				{dictionary}
				{updatePlayerOneScoreRound}
				{openDialog}
				yourTurn={gameInfo.yourTurn}
				{sendPlayToOpponent}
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
		height: 100vh;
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
</style>
