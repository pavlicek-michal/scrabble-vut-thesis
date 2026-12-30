<script lang="ts">
	// A board where a recorded game slowly plays itself
	import { DEMO } from '#lib/demo.ts';
	import { onMount } from 'svelte';
	import GameBoard, { type BoardTile } from './GameBoard.svelte';

	const TILE_DELAY = 130;
	const WORD_DELAY = 1700;
	const END_DELAY = 6000;
	const all = DEMO.flat();

	let shown = $state(DEMO[0]!.length);
	const lastWord = $derived.by(() => {
		let start = 0;
		for (const move of DEMO) {
			if (shown <= start + move.length) break;
			start += move.length;
		}
		return start;
	});
	const tiles: BoardTile[] = $derived(
		all.slice(0, shown).map((tile, i) => ({ ...tile, kind: i >= lastWord ? 'new' : 'placed' }))
	);

	onMount(() => {
		if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
			shown = all.length;
			return;
		}
		const wordEnds = DEMO.map((_, i) => DEMO.slice(0, i + 1).flat().length);
		let timer: ReturnType<typeof setTimeout>;
		function next() {
			const delay =
				shown === all.length ? END_DELAY : wordEnds.includes(shown) ? WORD_DELAY : TILE_DELAY;
			timer = setTimeout(() => {
				shown = shown === all.length ? DEMO[0]!.length : shown + 1;
				next();
			}, delay);
		}
		next();
		return () => clearTimeout(timer);
	});
</script>

<div aria-hidden="true"><GameBoard {tiles} /></div>
