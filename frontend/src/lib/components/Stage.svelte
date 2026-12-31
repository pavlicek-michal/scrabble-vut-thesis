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
</script>

<main style:--controls={controlsHeight}>
	<div class="score">{@render score()}</div>
	<div class="board">{@render board()}</div>
	<div class="controls">{@render controls()}</div>
	<div class="side">{@render side()}</div>
</main>

<style>
	main {
		--free: calc(100svh - var(--topbar) - 32px);
		display: grid;
		grid-template:
			'board score' auto
			'board side' minmax(0, 1fr)
			'controls side' auto / minmax(0, min(100vw - 420px, var(--free) - var(--controls) - 12px))
			minmax(300px, 380px);
		justify-content: center;
		gap: 12px 28px;
		height: calc(100svh - var(--topbar));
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
			--free: calc(100svh - var(--topbar) - 16px);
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
			/* The letters and buttons have to fit below the board. Not dvh: it grows when the phone
			   hides the address bar, and the board would change its size while scrolling. */
			max-width: clamp(300px, 100svh - 280px, 620px);
			width: 100%;
			margin-inline: auto;
			padding: 8px 6px 32px;
		}
		.controls {
			height: auto;
		}
		.side {
			overflow: visible;
			padding: 8px 8px 0;
		}
	}
</style>
