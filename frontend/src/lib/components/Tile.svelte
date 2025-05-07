<!-- 
	@file src/lib/components/Tile.svelte
	@author Michal Pavlíček (xpavlim00@stud.fit.vut.cz)
	@brief Component for a tile in the game.
	@details This component is responsible for rendering a tile in the game.
			 It handles drag and drop functionality, as well as the tile's
			 appearance and behavior when placed on the board or in the rack.

	Skrebl.cz - Czech online Scrabble game with AI analysis
	Bachelor's thesis project at VUT Brno, Faculty of Information Technology
	Department of Intelligent Systems

	Supervisor: Ing. Lukáš Semerád, Ph.D.
	2025
-->

<script>
	import { spring } from 'svelte/motion';
	import { draggingStore } from '$lib/stores/draggingStore.svelte.js';
	import { onMount } from 'svelte';
	import { LETTER_VALUES } from '$lib/game/scoreCalculation';

	let {
		letter = '',
		tile,
		placed = false,
		onBoard = false,
		calcScoreWrapper,
		yourTurn,
		justPlaced = false,
		toggleChooseJokerLetterDialog,
		updateTiles,
		switchTwoTiles
	} = $props();
	// for canceling play
	onMount(() => {
		if (tile) {
			tile.resetTilePosition = resetTilePosition;
		}
	});

	// any of these can mean a tile is a joker (displayed as a star in a white circle)
	let joker = $state(false);
	if (letter == '*' || tile.isJoker || tile.getValue() == 0) {
		joker = true;
	}

	let isDragging = $state(false);

	let tileElement = $state(null);

	// some nice values found through trial and error
	const springStiffness = 0.4;
	const springDamping = 0.9;

	let wasPlacedBeforeDrag = false;
	let originalContainer = null;
	onMount(() => {
		originalContainer = tileElement?.parentElement;
	});

	// spring is Svelte's way of animating values
	let tilePosition = spring(
		{ x: 0, y: 0 },
		{
			stiffness: springStiffness,
			damping: springDamping
		}
	);
	let dragStartX, dragStartY, initialX, initialY;

	/**
	 * Function to start dragging the tile.
	 * sets up the initial position and adds event listeners for mouse movement and release.
	 * @param event
	 */
	function startDrag(event) {
		if (placed || !yourTurn) return;

		isDragging = true;
		draggingStore.dragging = true;
		dragStartX = event.clientX;
		dragStartY = event.clientY;
		initialX = $tilePosition.x;
		initialY = $tilePosition.y;

		window.addEventListener('mousemove', updateDrag);
		window.addEventListener('mouseup', endDrag);

		document.body.style.cursor = 'grabbing';

		const mouseX = event.clientX;
		const mouseY = event.clientY;

		wasPlacedBeforeDrag = onBoard;

		onBoard = false;
	}

	/**
	 * Function to update the position of the tile while dragging.
	 * It calculates the new position based on the mouse movement and updates the tile's position accordingly.
	 * Also can switch tiles if the dragged tile is over another tile in the rack.
	 * @param event
	 */
	function updateDrag(event) {
		if (placed || !yourTurn) return;

		if (isDragging) {
			// how much the mouse moved since the last event
			const deltaX = event.clientX - dragStartX;
			const deltaY = event.clientY - dragStartY;

			// set the new position of the tile which is animated by spring
			tilePosition.set({ x: initialX + deltaX, y: initialY + deltaY });
			if (draggingStore.rackHoveredTile == null) {
				return;
			}
			// for switching tiles in the rack
			if (
				draggingStore.rackHoveredTile !== tileElement &&
				draggingStore.rackHoveredTileInstance.row == null &&
				draggingStore.rackHoveredTileInstance.col == null &&
				tile.row == null &&
				tile.col == null
			) {
				tilePosition = spring(
					{ x: 0, y: 0 },
					{
						stiffness: springStiffness,
						damping: springDamping
					}
				);
				dragStartX = event.clientX;
				dragStartY = event.clientY;
				switchTwoTiles(tile, draggingStore.rackHoveredTileInstance);
			}
		}
	}

	/**
	 * Function to clean up after dragging is finished.
	 */
	function cleanupDragging() {
		draggingStore.dragging = false;
		isDragging = false;
		window.removeEventListener('mousemove', updateDrag);
		window.removeEventListener('mouseup', endDrag);
		window.removeEventListener('touchmove', handleTouchMove, { passive: false });
		window.removeEventListener('touchend', handleTouchEnd);
		tileElement.blur();
	}

	/**
	 * Function to check if the tile can be placed on the hovered tile.
	 * It checks if the hovered tile is not null and if it is empty or already contains the dragged tile.
	 */
	function canPlaceTile() {
		return (
			draggingStore.hoveredTile !== null &&
			(draggingStore.hoveredTile.letterElement.children.length === 0 ||
				draggingStore.hoveredTile.letterElement.children[0] === tileElement)
		);
	}

	/**
	 * Function to place the tile on the hovered tile.
	 * It appends the tile element to the hovered tile's letter element and updates its position.
	 * If the tile is a joker, it opens a dialog to choose a letter.
	 * The hovered tile is a square on board where the tile is placed.
	 */
	function placeTileOnHovered() {
		draggingStore.hoveredTile.letterElement.appendChild(tileElement);

		tilePosition = spring(
			{ x: 0, y: 0 },
			{
				stiffness: springStiffness,
				damping: springDamping
			}
		);

		const tileCoords = draggingStore.hoveredTile.letterElement.id.split(':');
		const coordinates = [
			parseInt(tileCoords[0].split('-')[1]),
			parseInt(tileCoords[1].split('-')[1])
		];

		onBoard = true;
		tile.putOnBoard(coordinates[0], coordinates[1]);

		if (joker) {
			toggleChooseJokerLetterDialog(updateLetter);
		}

		updateTiles();
	}

	/**
	 * Function to update the letter of the tile.
	 * @param newLetter
	 */
	function updateLetter(newLetter) {
		letter = newLetter;
		tile.letter = newLetter;
	}

	/**
	 * Function to reset the tile to its original position.
	 * If no board tile was hovered, put the tile back in the rack.
	 */
	function resetTilePosition() {
		onBoard = false;
		originalContainer.appendChild(tileElement);

		tile.putInRack();

		if (wasPlacedBeforeDrag) {
			tilePosition = spring(
				{ x: initialX, y: initialY },
				{
					stiffness: springStiffness,
					damping: springDamping
				}
			);
		} else {
			tilePosition.set({ x: 0, y: 0 });
		}
	}

	/**
	 * Handles the end of the drag event.
	 * It checks if the tile can be placed on the hovered tile and either places it or resets its position.
	 * It also cleans up the dragging state and removes event listeners.
	 */
	function endDrag() {
		if (placed || !yourTurn) return;

		if (isDragging) {
			cleanupDragging();

			if (canPlaceTile()) {
				placeTileOnHovered();
			} else {
				resetTilePosition();
			}
			calcScoreWrapper();
		}

		document.body.style.cursor = 'auto';
	}

	/**
	 * Same functions as above, but for touch events.
	 * @param event
	 */
	function handleTouchStart(event) {
		if (placed || !yourTurn) return;

		event.preventDefault();

		isDragging = true;
		draggingStore.dragging = true;

		const touch = event.touches[0];
		dragStartX = touch.clientX;
		dragStartY = touch.clientY;
		initialX = $tilePosition.x;
		initialY = $tilePosition.y;

		// Add document-level event listeners for better tracking outside the element
		document.addEventListener('touchmove', handleTouchMove, { passive: false });
		document.addEventListener('touchend', handleTouchEnd);
		document.addEventListener('touchcancel', handleTouchEnd);

		document.body.style.cursor = 'grabbing';

		wasPlacedBeforeDrag = onBoard;
		onBoard = false;
	}

	/**
	 * Same functions as above, but for touch events.
	 * @param event
	 */
	function handleTouchMove(event) {
		if (placed || !yourTurn) return;

		if (isDragging) {
			const touch = event.touches[0];
			const deltaX = touch.clientX - dragStartX;
			const deltaY = touch.clientY - dragStartY;
			tilePosition.set({ x: initialX + deltaX, y: initialY + deltaY });

			// Find the element under the touch point
			const elementUnderTouch = document.elementFromPoint(touch.clientX, touch.clientY);
			// if elementUnderTouch doesn't contain class .tile
			if (
				elementUnderTouch &&
				elementUnderTouch.classList &&
				!elementUnderTouch.classList.contains('tile')
			) {
				draggingStore.hoveredTile = null;

				return;
			}
			// all .tile elemets remove style.backgroundColor
			const allTiles = document.querySelectorAll('.tile');
			allTiles.forEach((tile) => {
				tile.style.removeProperty('background-color');
			});

			elementUnderTouch.style.backgroundColor = '#c7a346';

			const boardTile = findBoardTileFromElement(elementUnderTouch);
			if (boardTile) {
				draggingStore.hoveredTile = boardTile;
			}
		}
	}

	function findBoardTileFromElement(element) {
		if (!element) return null;

		if (element.classList && element.classList.contains('tile')) {
			return {
				letterElement: element
			};
		}

		return null;
	}

	/**
	 * Same functions as above, but for touch events.
	 * @param event
	 */
	function handleTouchEnd(event) {
		if (placed || !yourTurn) return;

		if (isDragging) {
			cleanupDragging();

			if (canPlaceTile()) {
				console.log('can place tile');
				placeTileOnHovered();
			} else {
				resetTilePosition();
			}
			calcScoreWrapper();
		}

		// remove all backgroundColor from all .tile elements
		const allTiles = document.querySelectorAll('.tile');
		allTiles.forEach((tile) => {
			tile.style.removeProperty('background-color');
		});

		document.body.style.cursor = 'auto';
	}
</script>

<!-- svelte-ignore a11y_mouse_events_have_key_events -->
<!-- svelte-ignore event_directive_deprecated -->
<div
	bind:this={tileElement}
	class={`letter ${isDragging ? 'dragging' : onBoard ? 'on-board' : placed ? 'placed' : ''}`}
	class:justPlaced
	class:temp={tile?.temp}
	class:joker
	class:opponentTurn={!yourTurn}
	aria-grabbed={isDragging}
	role="button"
	tabindex="0"
	style="transform: translate({$tilePosition.x}px, {$tilePosition.y}px);"
	on:mousedown={startDrag}
	on:touchstart|preventDefault={handleTouchStart}
	on:touchmove={handleTouchMove}
	on:touchend={handleTouchEnd}
	on:mouseover={() => {
		draggingStore.rackHoveredTile = tileElement;
		draggingStore.rackHoveredTileInstance = tile;
	}}
	on:mouseout={() => {
		draggingStore.rackHoveredTile = null;
		draggingStore.rackHoveredTileInstance = null;
	}}
>
	<div class="letter-score">
		{#if !tile.isJoker && !tile.getValue() == 0}
			{LETTER_VALUES[letter.toUpperCase()]}
		{:else}
			0
		{/if}
	</div>
	{letter}
</div>

<style>
	* {
		user-select: none;
	}
	.joker::before {
		/* red circle inside */
		content: '';
		position: absolute;
		top: 50%;
		left: 50%;
		transform: translate(-50%, -50%);
		width: calc(var(--letter-size) - 12px);
		height: calc(var(--letter-size) - 12px);
		background-color: white;
		border-radius: 50%;
		pointer-events: none;
		z-index: -1;
		user-select: none;
	}
	.joker {
		color: var(--letter-green) !important;
	}
	.joker .letter-score {
		color: #fff;
	}
	/* Kept styles unchanged since they might be referenced elsewhere */
	.letter {
		width: var(--enlarged-letter-size);
		height: var(--enlarged-letter-size);

		background-color: var(--letter-green);

		border: 1px solid var(--letter-dark-green);
		border-radius: var(--border-radius);
		border-bottom: 8px solid #036508;
		box-sizing: border-box;
		box-shadow: 2px 2px 4px rgba(0, 0, 0, 0.3);

		display: flex;
		justify-content: center;
		align-items: center;

		font-size: 2rem;
		color: white;
		font-weight: bold;

		user-select: none;

		transition: margin 0.2s;

		position: absolute;

		transition:
			width 0.075s,
			height 0.075s,
			font-size 0.075s,
			margin 0.1s;
	}
	.opponentTurn {
		outline: none !important;
	}
	.letter-score {
		display: block;
		width: 30px;
		height: 25px;
		background-color: red;
		position: absolute;
		top: 95%;
		left: 50%;
		transform: translateX(-50%);
		font-size: 18px;
		font-weight: 700;
		text-align: center;
		border-radius: 3px;
		opacity: 1;

		user-select: none;
		pointer-events: none;

		z-index: 1000;
		transition: opacity 0.15s ease;
	}

	.dragging {
		outline: none !important;
		pointer-events: none !important;

		width: var(--letter-size);
		height: var(--letter-size);
		font-size: 20px;
		cursor: grab;

		z-index: 101;
	}
	.placed .letter-score,
	.dragging .letter-score {
		opacity: 0;
		width: 20px;
		height: 23px;

		top: 85%;

		font-size: 18px;
		font-weight: 500;
	}
	.placed:hover .letter-score {
		opacity: 1;
	}
	.letter:focus {
		outline: 6px solid orangered;
		outline-offset: 2px;
		z-index: 102;
	}
	.letter:hover {
		cursor: grab;
	}
	.letter:not(.on-board):focus {
		margin-top: -8px !important;
	}

	.on-board .letter-score {
		width: 14px;
		height: 20px;

		top: 95%;
		font-size: 16px;
		line-height: 17px;
	}

	.on-board,
	.placed {
		width: var(--letter-size);
		height: var(--letter-size);
		font-size: 20px;
		position: relative;
		z-index: 100;
	}

	.placed {
		outline: none !important;
	}
	.on-board {
		background-color: #1d9718 !important;
		border: 1px solid var(--letter-green) !important;
		border-bottom: 8px solid var(--letter-green) !important;
	}
	.justPlaced {
		background-color: #ffa500 !important;
		border: 1px solid #c76e00 !important;
		border-bottom: 8px solid #c76e00 !important;
	}
	.wrong-word {
		background-color: #ff0000 !important;
		border: 1px solid #c76e00 !important;
		border-bottom: 8px solid #c76e00 !important;
		animation: shake 0.55s ease-in-out forwards;
	}

	/* shake by rotating and change color to red briefly */
	@keyframes shake {
		0% {
			transform: rotate(0deg);
		}
		25% {
			transform: rotate(10deg);
			background: #ff0000 !important;
		}
		50% {
			transform: rotate(-10deg) scale(1.1);
		}
		75% {
			transform: rotate(10deg);
			background: #ff0000 !important;
		}
		100% {
			transform: rotate(0deg);
		}
	}

	.temp {
		/* background-color: grey !important;*/
		background-color: #4a90e2;
		border: 1px solid #2d5f9a !important;
		border-bottom: 8px solid #2d5f9a !important;
	}

	@media (max-width: 1470px) {
		.letter-score {
			width: 25px;
			height: 20px;
			top: 95%;
			font-size: 16px;
			line-height: 17px;
		}
		.on-board .letter-score {
			width: 14px;
			height: 20px;
			top: 95%;
			font-size: 16px;
			line-height: 17px;
		}
	}
	@media (max-width: 600px) {
		.on-board,
		.placed {
			font-size: 10px !important;
			border-bottom: 4px solid #036508 !important;
		}
		.on-board .letter-score {
			width: 10px;
			height: 16px;
			top: 100%;
			font-size: 12px;
			line-height: 17px;
			font-weight: 400;
		}

		.letter {
			font-size: 1.5rem;
			border-bottom: 4px solid #036508 !important;
		}
		.dragging {
			width: var(--enlarged-letter-size);
			height: var(--enlarged-letter-size);
			font-size: 1.5rem;
		}
		.letter-score {
			width: 15px;
			height: 20px;
			top: 95%;
			font-size: 14px;
			line-height: 20px;
			font-weight: 500;
		}
	}
</style>
