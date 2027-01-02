<script lang="ts">
	// A tile of the player. It can be dragged between the rack and the board, by mouse or touch,
	// or just tapped: from the rack to the cursor and from the board back to the rack.
	import { GLIDE, moveTiles } from '#lib/game/motion.ts';
	import type { RackTile } from '#lib/game/rack.ts';
	import { BOARD_SIZE, key } from '#lib/game/rules.ts';
	import type { GameSession } from '#lib/game/session.svelte.ts';
	import type { BoardZoom } from '#lib/game/zoom.svelte.ts';
	import { onDestroy } from 'svelte';
	import Tile from './Tile.svelte';

	type Props = {
		session: GameSession;
		zoom: BoardZoom;
		tile: RackTile;
		wrong: boolean;
		/** A joker was laid on the board and needs a letter. */
		onjoker: (id: number) => void;
	};
	let { session, zoom, tile, wrong, onjoker }: Props = $props();

	/** A shorter move is a tap. */
	const MIN_DRAG = 6;
	/** A finger would cover the square, so the tile is held above it. More than this and the finger
	 *  would be on the rack when the tile is on the last row. */
	const LIFT = 60;
	/** A tile held by a finger is at least this big. */
	const HELD = 46;
	/** The board gets bigger under a tile held still for this many milliseconds. */
	const HOLD = 220;
	const STILL = 8;

	let start: { x: number; y: number; id: number } | null = $state.raw(null);
	/** Where the dragged tile is seen. */
	let ghost = $state.raw({ x: 0, y: 0, size: 0 });
	let grabbed = { x: 0, y: 0 };
	let size = 0;
	let pointer: { clientX: number; clientY: number } | null = null;
	let held = { x: 0, y: 0, since: 0 };
	let dragged = $state(false);
	let touch = $state(false);
	const lift = $derived(touch ? LIFT : 0);
	type Spot = { x: number; y: number; size: number };
	/** Where the tile would be laid. It is seen right there, so that it is clear where it lands. */
	let target: Spot | null = $state.raw(null);
	/** Another tile laid there, seen at the place that it would get instead. */
	let replaced: { tile: RackTile; spot: Spot } | null = $state.raw(null);
	let element: HTMLElement | undefined = $state();
	const seen = $derived(target ?? ghost);

	function findTarget() {
		const square = session.hoveredSquare;
		target = replaced = null;
		if (square === null || !session.canLay) return;
		const row = Math.floor(square / BOARD_SIZE);
		const col = square % BOARD_SIZE;
		const other = session.laidAt(row, col);
		if (!other && !session.isFree(row, col)) return;
		target = spotOf(document.querySelector(`[data-square="${square}"]`));
		if (!other || other.id === tile.id) return;
		const home = element?.closest('[data-square], [data-slot]');
		const spot = spotOf(home);
		if (!home || !spot) return;
		// on an enlarged board it can be out of sight
		const middle = [spot.x + spot.size / 2, spot.y + spot.size / 2] as const;
		if (home.contains(document.elementFromPoint(...middle))) replaced = { tile: other, spot };
	}

	function spotOf(place: Element | null | undefined): Spot | null {
		const box = place?.getBoundingClientRect();
		return box ? { x: box.x, y: box.y, size: box.width } : null;
	}

	/** The square under the tile. The dragged tile itself is transparent for it. */
	function squareAt(event: { clientX: number; clientY: number }): number | null {
		const rack = document.querySelector('[data-slot]')?.getBoundingClientRect();
		if (rack && event.clientY >= rack.top && event.clientY <= rack.bottom) return null;
		// in a gap between squares it takes one of them
		for (const shift of [0, 3, -3]) {
			const found = document.elementFromPoint(event.clientX + shift, event.clientY - lift + shift);
			const square = found?.closest<HTMLElement>('[data-square]')?.dataset.square;
			if (square !== undefined) return Number(square);
		}
		return null;
	}

	/** The place on the rack nearest to the pointer, null if it is too far from the rack. */
	function placeAt(event: PointerEvent): number | null {
		const slots = [...document.querySelectorAll('[data-slot]')].map((slot) =>
			slot.getBoundingClientRect()
		);
		const [first, second] = slots;
		if (!first || !second) return null;
		const margin = first.height * 0.6;
		if (event.clientY < first.top - margin || event.clientY > first.bottom + margin) return null;
		const place = Math.floor((event.clientX - first.left) / (second.left - first.left));
		if (place < -1 || place > slots.length) return null;
		return Math.min(Math.max(place, 0), slots.length - 1);
	}

	function pointerdown(event: PointerEvent & { currentTarget: HTMLElement }) {
		if (event.button !== 0) return;
		event.currentTarget.setPointerCapture(event.pointerId);
		start = { x: event.clientX, y: event.clientY, id: event.pointerId };
		touch = event.pointerType === 'touch';
		const box = event.currentTarget.getBoundingClientRect();
		size = touch ? Math.max(box.width, HELD) : box.width;
		// a finger holds the middle of the tile, so that it is clear where it points
		grabbed = touch
			? { x: size / 2, y: size / 2 + LIFT }
			: { x: event.clientX - box.x, y: event.clientY - box.y };
		ghost = { x: box.x, y: box.y, size };
	}

	function pointermove(event: PointerEvent) {
		if (start?.id !== event.pointerId) return;
		// the button was released where the page couldn't see it
		if (!event.buttons) return void moveTiles(stop);
		const { clientX: x, clientY: y } = event;
		dragged ||= Math.hypot(x - start.x, y - start.y) >= MIN_DRAG;
		if (!dragged) return;
		session.lifted = tile.square !== null;
		pointer = { clientX: x, clientY: y };
		if (Math.hypot(x - held.x, y - held.y) > STILL) held = { x, y, since: event.timeStamp };
		session.hoveredSquare = squareAt(event);
		findTarget();
		const to = session.hoveredSquare === null ? placeAt(event) : null;
		// from the board it grows to the size of the others on the rack
		const slot = to !== null && !touch && document.querySelector('[data-slot]');
		const width = slot ? slot.getBoundingClientRect().width : size;
		const scale = width / size;
		ghost = { x: x - grabbed.x * scale, y: y - grabbed.y * scale, size: width };
		if (to !== (session.sorting?.to ?? null)) {
			session.sorting = to === null ? null : { id: tile.id, to };
		}
	}

	// a finger that rests above the board enlarges it, at the edge it moves it
	$effect(() => {
		if (!dragged || !touch) return;
		zoom.locked = true;
		let frame = requestAnimationFrame(function step(now) {
			frame = requestAnimationFrame(step);
			if (!pointer) return;
			const [x, y] = [pointer.clientX, pointer.clientY - LIFT];
			if (zoom.zoomed) zoom.push(x, y);
			else if (now - held.since < HOLD || session.hoveredSquare === null) return;
			else zoom.in(x, y);
			session.hoveredSquare = squareAt(pointer);
			findTarget();
		});
		return () => {
			zoom.locked = false;
			cancelAnimationFrame(frame);
		};
	});

	// the finger was the first of two that change the size of the board
	$effect(() => {
		if (zoom.pinching) stop();
	});

	function stop() {
		start = null;
		dragged = false;
		pointer = null;
		target = replaced = null;
		session.hoveredSquare = null;
		session.lifted = false;
		session.sorting = null;
	}

	function layAt(row: number, col: number) {
		session.lay(tile.id, row, col);
		// first the tile gets to its place, then the board gets bigger
		if (touch) {
			setTimeout(() => {
				if (tile.square?.row === row && tile.square.col === col) zoom.toSquare(key(row, col));
			}, GLIDE);
		}
		if (tile.letter === '*' && !tile.chosen) onjoker(tile.id);
	}

	function tap() {
		if (!session.canLay) return;
		if (tile.square) {
			// too small to be sure that this one was meant
			if (touch && !zoom.zoomed && zoom.useful) {
				zoom.toSquare(key(tile.square.row, tile.square.col));
			} else session.takeBack(tile.id);
		} else if (session.cursor) layAt(session.cursor.row, session.cursor.col);
		else session.selected = session.selected === tile.id ? null : tile.id;
	}

	function pointerup(event: PointerEvent) {
		if (start?.id !== event.pointerId) return;
		void moveTiles(() => drop(event));
	}

	function pointercancel(event: PointerEvent) {
		if (start?.id === event.pointerId) void moveTiles(stop);
	}

	onDestroy(() => {
		if (start) stop();
	});

	function drop(event: PointerEvent) {
		const square = squareAt(event);
		const place = placeAt(event);
		const wasDragged = dragged;
		stop();
		if (!wasDragged) return tap();
		if (square !== null && session.canLay) {
			const row = Math.floor(square / BOARD_SIZE);
			const col = square % BOARD_SIZE;
			if (tile.square?.row === row && tile.square.col === col) return;
			if (session.isFree(row, col) || session.laidAt(row, col)) return layAt(row, col);
		}
		if (tile.square) session.takeBack(tile.id);
		if (place !== null) session.reorder(tile.id, place);
	}
</script>

<!-- Not on the tile: if the browser stopped sending it the events, it would stay in the air. -->
<svelte:window
	onpointermove={pointermove}
	onpointerup={pointerup}
	onpointercancel={pointercancel}
/>

<div
	class={['draggable', { dragged, selected: session.selected === tile.id }]}
	data-tile={tile.id}
	data-rack-tile={tile.square ? undefined : tile.id}
	bind:this={element}
	role="button"
	tabindex="-1"
	onpointerdown={pointerdown}
>
	<Tile
		letter={tile.chosen ?? tile.letter}
		joker={tile.letter === '*'}
		kind={tile.square ? 'try' : 'rack'}
		{wrong}
	/>
</div>
{#snippet ghostOf(tile: RackTile, spot: Spot, aimed: boolean, onBoard: boolean)}
	<!-- outside of the board, which would cut it off -->
	<div
		class={['ghost', { aimed }]}
		data-ghost={tile.id}
		style:translate="{spot.x}px {spot.y}px"
		style:width="{spot.size}px"
		{@attach (node) => {
			document.body.append(node);
			return () => node.remove();
		}}
	>
		<Tile
			letter={tile.chosen ?? tile.letter}
			joker={tile.letter === '*'}
			kind={onBoard ? 'try' : 'rack'}
		/>
	</div>
{/snippet}
{#if replaced}{@render ghostOf(replaced.tile, replaced.spot, false, tile.square !== null)}{/if}
{#if dragged}{@render ghostOf(tile, seen, target !== null, target !== null)}{/if}

<style>
	.draggable {
		position: relative;
		touch-action: none;
		cursor: grab;
		outline: none; /* never reached by the keyboard, but typing after a click would show it */
		transition: translate 0.12s;
	}
	/* laid on the board but not played yet */
	:global([data-square]) > .draggable {
		outline: 2px solid #fff;
		outline-offset: -1px;
		border-radius: 11%;
	}
	@media (hover: hover) {
		.draggable:hover {
			translate: 0 -8%;
		}
		/* it stays in the frame around its word */
		:global([data-square]) > .draggable:hover {
			translate: none;
			filter: brightness(1.2);
		}
	}
	/* picked up from the rack */
	.draggable.selected {
		translate: 0 -24%;
		border-radius: 11%;
		box-shadow: 0 9px 10px -2px rgb(0 0 0 / 0.4);
	}
	.dragged {
		opacity: 0;
		pointer-events: none;
	}
	.ghost {
		position: fixed;
		top: 0;
		left: 0;
		z-index: 1000;
		border-radius: 11%;
		aspect-ratio: 1;
		pointer-events: none;
	}
	.aimed {
		z-index: 1001;
		box-shadow:
			0 0 0 2px #fff,
			0 0 0 5px var(--trial);
	}
</style>
