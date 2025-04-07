<script>
	import Tile from './Tile.svelte';
	import cancel from '$lib/images/icons/cancel.png';
	import random from '$lib/images/icons/random.png';
	import { isPlacementValid, playTiles } from '$lib/game/tilePlacement';
	import { spring } from 'svelte/motion';
	import { onMount } from 'svelte';
	import { getScoreForPlay } from '$lib/game/scoreCalculation';
	import { userStore } from '$lib/stores/userStore.svelte';

	let {
		tiles,
		shuffleRackTiles,
		dictionary,
		updatePlayerOneScoreRound,
		openDialog,
		yourTurn,
		sendPlayToOpponent,
		toggleChooseJokerLetterDialog
	} = $props();

	// Store tile instances
	let possibleLetters = [
		'A',
		'B',
		'C',
		'D',
		'E',
		'F',
		'G',
		'H',
		'I',
		'J',
		'K',
		'L',
		'M',
		'N',
		'O',
		'P',
		'Q',
		'R',
		'S',
		'T',
		'U',
		'V',
		'W',
		'X',
		'Y',
		'Z'
	];
	let letters = $state(generateRandomLetters());
	// Generate random letters
	function generateRandomLetters() {
		const randomLetters = [];
		for (let i = 0; i < 7; i++) {
			const randomIndex = Math.floor(Math.random() * possibleLetters.length);
			randomLetters.push(possibleLetters[randomIndex]);
		}
		return randomLetters;
	}

	// Initialize tile instances
	var indexCounter = $state(0);

	function initializeTileInstances() {}
	initializeTileInstances();

	function calcScoreWrapper() {
		const score = getScoreForPlay(tiles.filter((tile) => tile.isOnBoard()));
		updatePlayerOneScoreRound(score);
	}

	function moveTileOwnership() {
		for (const tile of tiles.filter((tile) => tile.isOnBoard())) {
			let id = 'x-' + tile.getPosition().row + ':y-' + tile.getPosition().col;
			document.getElementById(id).children[0].remove();
			tile.place();
		}
	}
</script>

<div id="player-section">
	<div id="player-letters" class:yourTurn class:opponentTurn={!yourTurn}>
		<button id="shuffle-letters" onclick={shuffleRackTiles}>
			<img src={random} alt="Shuffle" />
		</button>
		{#each tiles as tile (tile.id)}
			<div class="player-letter-wrapper">
				<Tile
					letter={tile.getLetter()}
					{tile}
					{calcScoreWrapper}
					{yourTurn}
					{toggleChooseJokerLetterDialog}
				/>
			</div>
		{/each}
		<button
			id="cancel-play"
			onclick={() => {
				for (const tile of tiles.filter((tile) => tile.isOnBoard())) {
					tile.resetTilePosition();
				}
				updatePlayerOneScoreRound(0);
			}}
		>
			<img src={cancel} alt="Cancel" />
		</button>
	</div>
	<div id="game-options">
		<button
			id="resign-game"
			onclick={() => {
				openDialog('resign');
			}}
		>
			Rezignovat
		</button>
		<button
			id="skip-turn"
			onclick={() => {
				openDialog('skip');
			}}
			class:opponentTurn={!yourTurn}
			disabled={!yourTurn}
		>
			Přeskočit
		</button>
		<button
			id="exchange-letters"
			onclick={() => {
				openDialog('exchange');
			}}
			class:opponentTurn={!yourTurn}
			disabled={!yourTurn}
		>
			Výměna
		</button>
		<button
			id="confirm-play"
			onclick={() => {
				let tilesOnBoard = tiles.filter((tile) => tile.isOnBoard());
				let result = playTiles(tilesOnBoard, dictionary);

				if (result) {
					let { words, points, playedTiles, scrabbleNotation } = result;

					moveTileOwnership();

					sendPlayToOpponent(words, points, playedTiles, scrabbleNotation);
				} else {
					// find all DOM that have class on-board
					let DOMTilesOnBoard = document.querySelectorAll('.on-board');
					// for each tile add class .wrong-word and remove it after 0.5s
					DOMTilesOnBoard.forEach((tile) => {
						tile.classList.add('wrong-word');
						setTimeout(() => {
							tile.classList.remove('wrong-word');
						}, 550);
					});
				}
			}}
			class:opponentTurn={!yourTurn}
			disabled={!yourTurn}
		>
			Odeslat
		</button>
	</div>
</div>

<style>
	.opponentTurn:hover :global(.letter) {
		margin-top: 0 !important;
	}
	.player-letter-wrapper:hover :global(.letter) {
		margin-top: -8px;
	}

	#player-section {
		width: calc(15 * var(--letter-size) + 14 * 3px);
		min-width: calc(15 * var(--letter-size) + 14 * 3px);
		max-width: calc(15 * var(--letter-size) + 14 * 3px);
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: 10px;
		margin: 0 auto;
	}

	#player-letters {
		display: flex;
		justify-content: space-between;
		align-items: center;
		max-width: calc((var(--letter-size) * 15) + var(--tile-gap) * 14);
		width: 100%;
		box-sizing: border-box;
		border-radius: var(--border-radius);
		position: relative;
		user-select: none;
		background-color: var(--brownish);
		padding: 10px;
	}

	#game-options {
		display: flex;
		gap: 10px;
		width: 100%;
	}

	#game-options button {
		padding: 15px;
		border: none;
		border-radius: var(--border-radius);
		box-sizing: border-box;
		width: 100%;
		font-size: 1.2rem;
		font-weight: 500;
		background-color: var(--primary);
		cursor: pointer;
		transition: background-color 0.2s ease;
	}
	#game-options button:hover {
		background-color: #ffcb2f;
	}
	#game-options #confirm-play {
		background-color: #1e90ff;
		color: white;
		font-weight: bold;
		transition: background-color 0.2s ease;
		border: 2px solid white;
		box-shadow: 0 0 0 1px #1e90ff;
	}
	#game-options #confirm-play:hover {
		background-color: #1e90ffcc;
	}

	.player-letter-wrapper {
		display: flex;
		justify-content: center;
		align-items: center;
		width: var(--enlarged-letter-size);
		height: var(--enlarged-letter-size);
	}

	#shuffle-letters {
		width: var(--enlarged-letter-size);
		height: var(--enlarged-letter-size);
		border: 3px solid var(--primary);
		border-radius: var(--border-radius);
		text-align: center;
		background-color: var(--primary);
		font-size: 2.5rem;
		display: flex;
		align-items: center;
		justify-content: center;
		flex-direction: column;
		cursor: pointer;
		transition:
			background-color 0.2s ease,
			border-color 0.2s ease;
	}
	#shuffle-letters:hover {
		background-color: #ffcb2f;
	}
	#shuffle-letters:disabled {
		background-color: var(--brownish);
		border-color: var(--bg-orange);
		cursor: not-allowed;
	}

	#cancel-play {
		width: var(--enlarged-letter-size);
		height: var(--enlarged-letter-size);
		border: 3px solid var(--primary);
		border-radius: var(--border-radius);
		display: flex;
		justify-content: center;
		align-items: center;
		color: white;
		background-color: var(--primary);
		font-size: var(--enlarged-letter-size);
		line-height: var(--enlarged-letter-size);
		display: flex;
		align-items: center;
		justify-content: center;
		flex-direction: column;
		vertical-align: middle;
		cursor: pointer;
		transition: background-color 0.2s ease;
	}
	#cancel-play:hover {
		background-color: #ffcb2f;
	}
	.opponentTurn {
		filter: brightness(50%) !important;
	}
	button:disabled {
		cursor: not-allowed !important;
	}
	#confirm-play:disabled {
		background-color: #1e90ff !important;
		filter: brightness(50%) !important;
	}
	button:disabled:hover {
		background-color: var(--primary) !important;
	}
</style>
