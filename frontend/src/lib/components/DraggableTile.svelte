<script lang="ts">
	// A tile of the player. It can be dragged between the rack and the board, by mouse or touch,
	// or just tapped: from the rack to the cursor and from the board back to the rack.
	import { moveTiles } from '#lib/game/motion.ts';
	import type { RackTile } from '#lib/game/rack.ts';
	import { BOARD_SIZE } from '#lib/game/rules.ts';
	import type { GameSession } from '#lib/game/session.svelte.ts';
	import Tile from './Tile.svelte';

	type Props = {
		session: GameSession;
		tile: RackTile;
		wrong: boolean;
		/** A joker was laid on the board and needs a letter. */
		onjoker: (id: number) => void;
	};
	let { session, tile, wrong, onjoker }: Props = $props();

	/** A shorter move is a tap. */
	const MIN_DRAG = 6;
	/** A finger would cover the square, so the tile is held above it. */
	const LIFT = 46;

	let start: { x: number; y: number } | null = $state.raw(null);
	let offset = $state.raw({ x: 0, y: 0 });
	let dragged = $state(false);
	let touch = $state(false);
	const lift = $derived(touch ? LIFT : 0);

	/** The square under the tile. The dragged tile itself is transparent for it. */
	function squareAt(event: PointerEvent): number | null {
		const rack = document.querySelector('[data-slot]')?.getBoundingClientRect();
		if (rack && event.clientY >= rack.top && event.clientY <= rack.bottom) return null;
		const element = document.elementFromPoint(event.clientX, event.clientY - lift);
		const square = element?.closest<HTMLElement>('[data-square]')?.dataset.square;
		return square === undefined ? null : Number(square);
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
		start = { x: event.clientX, y: event.clientY };
		touch = event.pointerType === 'touch';
	}

	function pointermove(event: PointerEvent) {
		if (!start) return;
		offset = { x: event.clientX - start.x, y: event.clientY - start.y };
		dragged ||= Math.hypot(offset.x, offset.y) >= MIN_DRAG;
		if (!dragged) return;
		session.hoveredSquare = squareAt(event);
		const to = session.hoveredSquare === null ? placeAt(event) : null;
		if (to !== (session.sorting?.to ?? null)) {
			session.sorting = to === null ? null : { id: tile.id, to };
		}
	}

	function stop() {
		start = null;
		dragged = false;
		offset = { x: 0, y: 0 };
		session.hoveredSquare = null;
		session.sorting = null;
	}

	function layAt(row: number, col: number) {
		session.lay(tile.id, row, col);
		if (tile.letter === '*' && !tile.chosen) onjoker(tile.id);
	}

	function tap() {
		if (!session.canLay) return;
		if (tile.square) session.takeBack(tile.id);
		else if (session.cursor) layAt(session.cursor.row, session.cursor.col);
		else session.selected = session.selected === tile.id ? null : tile.id;
	}

	function pointerup(event: PointerEvent) {
		if (!start) return;
		void moveTiles(() => drop(event));
	}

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
			if (session.isFree(row, col)) return layAt(row, col);
		}
		if (tile.square) session.takeBack(tile.id);
		if (place !== null) session.reorder(tile.id, place);
	}
</script>

<div
	class={['draggable', { dragged, selected: session.selected === tile.id }]}
	style:transform={dragged
		? `translate(${offset.x}px, ${offset.y - lift}px) scale(${touch && tile.square ? 1.6 : 1})`
		: undefined}
	data-tile={tile.id}
	data-rack-tile={tile.square ? undefined : tile.id}
	role="button"
	tabindex="-1"
	onpointerdown={pointerdown}
	onpointermove={pointermove}
	onpointerup={pointerup}
	onpointercancel={() => moveTiles(stop)}
>
	<Tile letter={tile.chosen ?? tile.letter} joker={tile.letter === '*'} kind="rack" {wrong} />
</div>

<style>
	.draggable {
		position: relative;
		touch-action: none;
		cursor: grab;
		transition: translate 0.12s;
	}
	/* laid on the board but not played yet */
	:global([data-square]) > .draggable {
		outline: 2px solid #fff;
		outline-offset: -1px;
		border-radius: 11%;
	}
	.selected {
		translate: 0 -14%;
		outline: 3px solid var(--trial);
		outline-offset: 2px;
		border-radius: var(--radius);
	}
	.dragged {
		z-index: 1000;
		pointer-events: none;
		cursor: grabbing;
		transition: none;
	}
</style>
