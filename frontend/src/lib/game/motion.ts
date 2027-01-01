import { tick } from 'svelte';

const ANIMATION = 'move-tile';
/** How long a tile glides, in milliseconds. */
export const GLIDE = 170;

const playerTiles = () => [...document.querySelectorAll<HTMLElement>('[data-tile]')];

/**
 * Makes a change of the player's tiles and lets every tile glide from where it was seen to its new
 * place, also between the rack and the board.
 */
export async function moveTiles(change: () => void) {
	const before = new Map(
		playerTiles().map((tile) => [tile.dataset.tile, tile.getBoundingClientRect()])
	);
	// a dragged tile is seen at another place than where it belongs, and so is the one it replaces
	for (const ghost of document.querySelectorAll<HTMLElement>('[data-ghost]')) {
		before.set(ghost.dataset.ghost, ghost.getBoundingClientRect());
	}
	change();
	await tick();
	if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
	for (const tile of playerTiles()) {
		for (const old of tile.getAnimations()) if (old.id === ANIMATION) old.cancel();
		const from = before.get(tile.dataset.tile);
		const to = tile.getBoundingClientRect();
		if (!from || Math.hypot(from.x - to.x, from.y - to.y) < 1) continue;
		const start = `translate(${from.x - to.x}px, ${from.y - to.y}px) scale(${from.width / to.width})`;
		tile.dataset.moving = '';
		const animation = tile.animate(
			[
				{ transform: start, transformOrigin: '0 0', zIndex: 10 },
				{ transform: 'none', transformOrigin: '0 0', zIndex: 10 }
			],
			{ id: ANIMATION, duration: GLIDE, easing: 'cubic-bezier(0.2, 0.8, 0.3, 1)' }
		);
		animation.onfinish = () => delete tile.dataset.moving;
	}
}
