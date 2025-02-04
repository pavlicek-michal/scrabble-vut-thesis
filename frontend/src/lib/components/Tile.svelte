<script>
	import { spring } from 'svelte/motion';
	import { draggingStore } from '$lib/stores/draggingStore.svelte.js';
	import { onMount } from 'svelte';

	let { letter = '', placed = false } = $props();
	let letterDOM = null;
	let dragging = $state(false);

	let originalParent = null;
	onMount(() => {
		originalParent = letterDOM.parentElement;
	});

	let position = spring(
		{ x: 0, y: 0 },
		{
			stiffness: 0.9,
			damping: 0.9
		}
	);
	let startX, startY, originalX, originalY;

	function handleMouseDown(e) {
		dragging = true;
		draggingStore.dragging = true;
		startX = e.clientX;
		startY = e.clientY;
		originalX = $position.x;
		originalY = $position.y;

		// Add global listeners for drag
		window.addEventListener('mousemove', handleMouseMove);
		window.addEventListener('mouseup', handleMouseUp);

		// styles
		letterDOM.parentElement.style.zIndex = 100;

		// cursor
		document.body.style.cursor = 'grabbing';

		placed = false;
	}

	function handleMouseMove(e) {
		if (dragging) {
			const dx = e.clientX - startX;
			const dy = e.clientY - startY;
			position.set({ x: originalX + dx, y: originalY + dy });
		}
	}

	function handleMouseUp() {
		if (dragging) {
			draggingStore.dragging = false;
			dragging = false;
			window.removeEventListener('mousemove', handleMouseMove);
			window.removeEventListener('mouseup', handleMouseUp);
			// remove focus on the tile
			letterDOM.blur();

			// where to place the tile?
			if (draggingStore.hoveredTile !== null) {
				console.log(letterDOM);

				draggingStore.hoveredTile.letterDOM.appendChild(letterDOM);

				position = spring(
					{
						x: 0,
						y: 0
					},
					{
						stiffness: 0.5,
						damping: 0.5
					}
				);

				placed = true;
			} else {
				originalParent.appendChild(letterDOM);

				position.set({ x: 0, y: 0 });

				letterDOM.parentElement.style.zIndex = 1;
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
	style="transform: translate({$position.x}px, {$position.y}px);"
	onmouseover={() => {
		if (placed) return;

		letterDOM.style.marginTop = '-16px';
	}}
	onmouseout={() => {
		letterDOM.style.marginTop = '0px';
	}}
	onfocus={() => {
		if (placed) return;

		letterDOM.style.marginTop = '-16px';
	}}
	onblur={() => {
		letterDOM.style.marginTop = '0px';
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

		z-index: 1;
		user-select: none;

		transition: margin 0.2s;
	}
	.dragging {
		outline: none !important;
		pointer-events: none !important;

		width: var(--letter-size);
		height: var(--letter-size);
		font-size: 20px;
		cursor: grab;
	}
	.letter:focus {
		outline: 6px solid orangered;
		outline-offset: 2px;
	}
	.letter:hover {
		cursor: grab;
	}

	.placed {
		width: var(--letter-size);
		height: var(--letter-size);
		font-size: 20px;
	}
</style>
