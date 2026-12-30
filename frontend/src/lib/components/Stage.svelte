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
		--free: calc(100dvh - var(--topbar) - 32px);
		display: grid;
		grid-template:
			'board score' auto
			'board side' minmax(0, 1fr)
			'controls side' auto / minmax(0, min(100vw - 420px, var(--free) - var(--controls) - 12px))
			minmax(300px, 380px);
		justify-content: center;
		gap: 12px 28px;
		height: calc(100dvh - var(--topbar));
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
	@media (min-width: 900px) and (max-height: 800px) {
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
	@media (max-width: 899px) {
		main {
			display: flex;
			flex-direction: column;
			align-items: stretch;
			gap: 10px;
			height: auto;
			max-width: 620px;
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
