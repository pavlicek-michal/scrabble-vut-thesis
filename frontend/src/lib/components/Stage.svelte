<script lang="ts">
	// Layout of the pages with a board: as big a board as fits the window, the rest beside it.
	// On a phone everything is in one column.
	import type { Snippet } from 'svelte';

	type Props = {
		score: Snippet;
		board: Snippet;
		/** Below the board, or beside it in low windows. */
		controls: Snippet;
		side: Snippet;
		/** Height of the controls. */
		controlsHeight: string;
	};
	let { score, board, controls, side, controlsHeight }: Props = $props();

	// Browsers on phones hide their bars while the page scrolls and some of them make the page
	// higher by that, even in svh. The board mustn't change its size, so only the lowest height
	// counts until the phone is turned.
	const measure = () => ({
		width: document.documentElement.clientWidth,
		height: document.documentElement.clientHeight
	});
	let screen = $state.raw(measure());
	function onresize() {
		const now = measure();
		const turned = now.width !== screen.width;
		if (turned || now.height < screen.height || !matchMedia('(pointer: coarse)').matches) {
			screen = now;
		}
	}
</script>

<svelte:window {onresize} />

<main class="stage" style:--controls={controlsHeight} style:--screen="{screen.height}px">
	<div class="score">{@render score()}</div>
	<div class="board">{@render board()}</div>
	<div class="controls">{@render controls()}</div>
	<div class="side">{@render side()}</div>
</main>

<style>
	/* on a phone the score is the header, see also the header in (app)/+layout.svelte */
	@media (max-width: 899px) and (max-aspect-ratio: 5/4), (max-width: 639px) {
		:global(:root:has(main.stage)) {
			--topbar: 0px;
		}
	}
	main {
		--free: calc(var(--screen) - var(--topbar) - 32px);
		display: grid;
		grid-template:
			'board score' auto
			'board side' minmax(0, 1fr)
			'controls side' auto / minmax(0, min(100vw - 420px, var(--free) - var(--controls) - 12px))
			minmax(300px, 380px);
		justify-content: center;
		gap: 12px 28px;
		height: calc(var(--screen) - var(--topbar));
		min-height: 480px;
		padding: 16px 20px;
	}
	.score {
		grid-area: score;
	}
	.board {
		grid-area: board;
	}
	.controls {
		grid-area: controls;
		display: grid;
		align-content: start;
		gap: 8px;
		height: var(--controls);
	}
	.side {
		grid-area: side;
		display: flex;
		flex-direction: column;
		gap: 16px;
		min-height: 0;
		overflow-y: auto;
		scrollbar-width: thin;
	}
	/* low windows, also phones turned to the side */
	@media (min-width: 640px) and (max-height: 800px) and (min-aspect-ratio: 5/4) {
		main {
			grid-template:
				'board score' auto
				'board controls' auto
				'board side' minmax(0, 1fr) / minmax(0, min(100vw - 420px, var(--free)))
				minmax(300px, 400px);
		}
		.controls {
			height: auto;
		}
	}
	@media (max-height: 480px) {
		main {
			min-height: 0;
			padding-block: 8px;
			--free: calc(var(--screen) - var(--topbar) - 16px);
		}
	}
	@media (max-width: 899px) and (max-aspect-ratio: 5/4), (max-width: 639px) {
		main {
			min-height: 0;
			display: flex;
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
			height: auto;
			/* the letters and buttons have to fit below the board */
			max-width: clamp(300px, var(--screen) - 264px, 760px);
			width: 100%;
			margin-inline: auto;
			padding: 0 6px 32px;
		}
		/* from edge to edge of the screen */
		.score {
			margin-inline: calc(50% - 50vw);
			background-color: var(--tile);
		}
		.score > :global(*) {
			max-width: 760px;
			margin-inline: auto;
		}
		.controls {
			height: auto;
		}
		.side {
			overflow: visible;
			padding: 8px 8px 0;
		}
	}
	/* common phones: small gaps, so that the board can be as wide as the screen */
	@media (max-width: 480px) {
		main {
			gap: 6px;
			max-width: clamp(300px, var(--screen) - 232px, 480px);
		}
		.controls {
			gap: 6px;
		}
	}
</style>
