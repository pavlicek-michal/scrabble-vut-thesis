<script>
	import { spring } from 'svelte/motion';
	import { draggingStore } from '$lib/stores/draggingStore.svelte.js';
	import { tilesStore } from '$lib/stores/tilesStore.svelte';
	import { onMount } from 'svelte';

	export const placeTile = () => {
		console.log('Placing tile: ', letter);
		isPlaced = true;
	};

	let { letter = '', placed = false } = $props();
	let letterDOM = null;
	let dragging = $state(false);
	let stiffness = 0.4;
	let damping = 0.9;
	let wasPlacedBeforeLifting = false;

	let isPlaced = $state(false);

	let originalParent = null;
	onMount(() => {
		originalParent = letterDOM.parentElement;
	});

	let position = spring(
		{ x: 0, y: 0 },
		{
			stiffness: stiffness,
			damping: damping
		}
	);
	let startX, startY, originalX, originalY;

	function handleMouseDown(e) {
		if (isPlaced) return;

		dragging = true;
		draggingStore.dragging = true;
		startX = e.clientX;
		startY = e.clientY;
		originalX = $position.x;
		originalY = $position.y;

		// Add global listeners for drag
		window.addEventListener('mousemove', handleMouseMove);
		window.addEventListener('mouseup', handleMouseUp);

		// cursor
		document.body.style.cursor = 'grabbing';

		// get mouse pos
		const mouseX = e.clientX;
		const mouseY = e.clientY;

		wasPlacedBeforeLifting = placed;

		tilesStore.toBePlaced = tilesStore.toBePlaced.filter((tile) => tile.letterDOM !== letterDOM);
		placed = false;
	}

	function handleMouseMove(e) {
		if (isPlaced) return;

		if (dragging) {
			const dx = e.clientX - startX;
			const dy = e.clientY - startY;
			position.set({ x: originalX + dx, y: originalY + dy });
		}
	}

	function handleMouseUp() {
		if (isPlaced) return;

		if (dragging) {
			draggingStore.dragging = false;
			dragging = false;
			window.removeEventListener('mousemove', handleMouseMove);
			window.removeEventListener('mouseup', handleMouseUp);
			// remove focus on the tile
			letterDOM.blur();

			// where to place the tile?
			if (
				draggingStore.hoveredTile !== null &&
				// TODO: If placing over another not yet placed tile, it could replace it
				(draggingStore.hoveredTile.letterDOM.innerHTML === '' ||
					draggingStore.hoveredTile.letterDOM.children[0] == letterDOM)
			) {
				draggingStore.hoveredTile.letterDOM.appendChild(letterDOM);

				position = spring(
					{
						x: 0,
						y: 0
					},
					{
						stiffness: stiffness,
						damping: damping
					}
				);

				let letterDOMCoords = draggingStore.hoveredTile.letterDOM.id.split(':');
				let coords = [
					parseInt(letterDOMCoords[0].split('-')[1]),
					parseInt(letterDOMCoords[1].split('-')[1])
				];

				tilesStore.toBePlaced.push({ letter, letterDOM, coords, placeTile });
				placed = true;
			} else {
				originalParent.appendChild(letterDOM);

				if (wasPlacedBeforeLifting) {
					position = spring(
						{
							x: originalX,
							y: originalY
						},
						{
							stiffness: stiffness,
							damping: damping
						}
					);
				} else {
					position.set({ x: 0, y: 0 });
				}
			}
		}

		document.body.style.cursor = 'auto';
	}
</script>

<div
	bind:this={letterDOM}
	class={`letter ${dragging ? 'dragging' : placed ? 'placed' : ''}`}
	onmousedown={handleMouseDown}
	aria-grabbed={dragging}
	role="button"
	tabindex="0"
	style="transform: translate({$position.x}px, {$position.y}px); background-color: {isPlaced
		? 'red !important'
		: ''}"
	onmouseover={() => {
		if (placed) return;
	}}
	onfocus={() => {
		if (placed) return;
	}}
>
	{letter}
</div>

<style>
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
	.dragging {
		outline: none !important;
		pointer-events: none !important;

		width: var(--letter-size);
		height: var(--letter-size);
		font-size: 20px;
		cursor: grab;

		z-index: 101;
	}
	.letter:focus {
		outline: 6px solid orangered;
		outline-offset: 2px;
		z-index: 102;
	}
	.letter:hover {
		cursor: grab;
	}

	.placed {
		width: var(--letter-size);
		height: var(--letter-size);
		font-size: 20px;
		position: relative;
		z-index: 100;

		background-color: #1d9718;
		border: 1px solid var(--letter-green);
		border-bottom: 8px solid var(--letter-green);
	}
</style>
