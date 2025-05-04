<!-- 
	@file src/lib/components/Rack.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for displaying the player's rack of letters in a Scrabble game.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import Tile from './Tile.svelte';
	import cancel from '$lib/images/icons/cancel.png';
	import random from '$lib/images/icons/random.png';
	import { isPlacementValid, playTiles } from '$lib/game/tilePlacement';
	import { spring } from 'svelte/motion';
	import { onMount } from 'svelte';
	import { getScoreForPlay } from '$lib/game/scoreCalculation';
	import { userStore } from '$lib/stores/userStore.svelte';
	import more from '$lib/images/icons/more.png';
	import bag from '$lib/images/icons/bag.png';
	import return_letters from '$lib/images/icons/return.png';

	let {
		tiles,
		shuffleRackTiles,
		switchTwoTiles,
		updatePlayerOneScoreRound,
		openDialog,
		yourTurn,
		sendPlayToOpponent,
		toggleChooseJokerLetterDialog,
		updateTiles,
		checkWordsValidity,
		difficulty
	} = $props();

	let tilesOnBoard = $derived(tiles.filter((tile) => tile.isOnBoard()));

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

		placementValid = isPlacementValid(tiles.filter((tile) => tile.isOnBoard()));
	}

	function moveTileOwnership() {
		for (const tile of tiles.filter((tile) => tile.isOnBoard())) {
			let id = 'x-' + tile.getPosition().row + ':y-' + tile.getPosition().col;
			document.getElementById(id).children[0].remove();
			tile.place();
		}
	}

	let displayDropdown = $state(false);

	let placementValid = $state(false);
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
					{switchTwoTiles}
					{tile}
					{calcScoreWrapper}
					{yourTurn}
					{toggleChooseJokerLetterDialog}
					{updateTiles}
				/>
			</div>
		{/each}
		<button
			id="cancel-play"
			class:return-disabled={tiles.filter((tile) => tile.isOnBoard()).length === 0}
			onclick={() => {
				for (const tile of tiles.filter((tile) => tile.isOnBoard())) {
					tile.resetTilePosition();
				}
				updatePlayerOneScoreRound(0);

				placementValid = false;

				updateTiles();
			}}
		>
			<img
				src={return_letters}
				alt="Cancel"
				width="40px"
				class:return-disabled={tiles.filter((tile) => tile.isOnBoard()).length === 0}
			/>
		</button>
	</div>
	<div id="game-options">
		<button
			id="resign-game"
			onclick={() => {
				openDialog('resign');
			}}
		>
			Vzdát se
		</button>
		<button
			id="skip-turn"
			onclick={() => {
				openDialog('skip');
			}}
			class:opponentTurn={!yourTurn}
			disabled={!yourTurn}
		>
			Přeskočit tah
		</button>
		<button
			id="exchange-letters"
			onclick={() => {
				openDialog('exchange');
			}}
			class:opponentTurn={!yourTurn}
			disabled={!yourTurn}
		>
			Výměna písmen
		</button>
		<button
			id="confirm-play"
			onclick={async () => {
				let tilesOnBoard = tiles.filter((tile) => tile.isOnBoard());
				let result = await playTiles(tilesOnBoard, checkWordsValidity);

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
			class:wrong-word={!placementValid}
		>
			Odeslat
		</button>
	</div>
	<div id="mobile-game-options">
		<div class="dropdown">
			<button
				id="three-dots"
				class="icon-button"
				onclick={() => {
					displayDropdown = !displayDropdown;
				}}
			>
				<img src={more} alt="" />
			</button>
			<div class="dropdown-content" class:show={displayDropdown}>
				<button
					class="dropdown-item"
					onclick={() => {
						openDialog('resign');
						displayDropdown = false;
					}}>Vzdát se</button
				>
				<button
					class="dropdown-item"
					onclick={() => {
						openDialog('skip');
						displayDropdown = false;
					}}>Přeskočit tah</button
				>
				<button
					class="dropdown-item"
					onclick={() => {
						openDialog('exchange');
						displayDropdown = false;
					}}>Výměna písmen</button
				>
			</div>
		</div>
		<button id="letter-bag" class="icon-button">
			<img src={bag} alt="" />
		</button>
		<button
			id="confirm-play"
			onclick={async () => {
				let tilesOnBoard = tiles.filter((tile) => tile.isOnBoard());
				let result = await playTiles(tilesOnBoard, checkWordsValidity);

				console.log('Result:', result);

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
			class:wrong-word={!placementValid}
		>
			Odeslat
		</button>
	</div>
</div>

<style>
	.return-disabled {
		cursor: not-allowed !important;
		filter: brightness(60%) !important;
	}

	.wrong-word {
		background-color: red !important;
		outline: 2px solid red !important;

		cursor: not-allowed !important;
	}

	#mobile-game-options {
		display: none;
	}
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

	@media (max-width: 600px) {
		#game-options {
			display: none;
		}
		#mobile-game-options {
			display: flex;
			gap: 10px;
			width: 100%;
			padding-top: 10px;
		}
		#mobile-game-options button {
			border: none;
			border-radius: var(--border-radius);
		}
		#mobile-game-options .icon-button {
			border: none;
			border-radius: var(--border-radius);
			box-sizing: border-box;
			min-width: 50px;
			width: 50px !important;
			max-width: 50px !important;
			height: 50px;
			font-size: 1.2rem;
			font-weight: 500;
			background-color: var(--primary);
			cursor: pointer;
			transition: background-color 0.2s ease;
		}
		#mobile-game-options button:hover {
			background-color: #ffcb2f;
		}
		#mobile-game-options #confirm-play {
			width: 100%;
			max-width: 100%;
			background-color: #1e90ff;
			color: #fff;
			font-size: 1.2rem;
			font-weight: 700;
		}

		#player-letters {
			width: 100%;

			padding: 5px;
		}

		#shuffle-letters img {
			max-width: var(--letter-size);
			max-height: var(--letter-size);
			font-size: 1.5rem;
			touch-action: manipulation;
		}
		#cancel-play img {
			max-width: var(--letter-size);
			max-height: var(--letter-size);
			font-size: 1.5rem;
			touch-action: manipulation;
		}

		#player-section {
			width: 100% !important;
			min-width: 100% !important;
		}
		.icon-button {
			display: flex;
			align-items: center;
			justify-content: center;
		}
		.icon-button img {
			width: 30px;
			height: 30px;
			font-size: 1.5rem;
			touch-action: manipulation;
		}

		.dropdown {
			position: relative;
			display: inline-block;
		}

		.dropdown-content {
			display: none;
			position: absolute;
			bottom: 60px;
			left: 0;
			background-color: var(--brownish);
			min-width: 180px;
			box-shadow: 0px 8px 16px 0px rgba(0, 0, 0, 0.2);
			border-radius: var(--border-radius);
			z-index: 1000;
		}

		.show {
			display: block;
		}

		.dropdown-item {
			display: block;
			width: 100%;
			padding: 12px 15px !important;
			text-align: left;
			background-color: transparent !important;
			color: #333;
			height: auto !important;
			min-height: 45px;
			max-width: 100%;
			font-size: 1rem !important;
			border-bottom: 1px solid rgba(0, 0, 0, 0.1);
		}

		.dropdown-item:last-child {
			border-bottom: none;
		}

		.opponentTurn {
			filter: brightness(50%) !important;
		}

		#cancel-play,
		#shuffle-letters {
			font-size: 1rem;
		}
	}
</style>
