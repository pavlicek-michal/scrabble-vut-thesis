<script lang="ts" module>
	/**
	 * rack: owned by the player and movable, placed: played, new: the last word,
	 * try: a move being looked at in the analysis, clear: the square is seen through it
	 */
	export type TileKind = 'rack' | 'placed' | 'new' | 'try' | 'clear';
</script>

<script lang="ts">
	// A letter tile. It fills the width of its parent and everything inside scales with it.
	import { LETTER_VALUES } from '#lib/game/rules.ts';

	type Props = {
		letter: string;
		joker?: boolean;
		kind?: TileKind;
		/** Shakes the tile, the word was refused. */
		wrong?: boolean;
	};
	let { letter, joker = false, kind = 'placed', wrong = false }: Props = $props();
</script>

<div class="tile">
	<div class={['letter', kind, { joker, wrong }]}>
		{#if letter === '*'}
			<svg viewBox="0 0 24 24" role="img" aria-label="žolík">
				<path
					d="M12 2l3 7 7.5.6-5.7 4.9 1.8 7.3-6.600-3.900-6.600 3.900 1.800-7.300L1.500 9.600 9 9z"
				/>
			</svg>
			<span class="visually-hidden">*</span>
		{:else}
			{letter}
			<span class="value">{joker ? 0 : LETTER_VALUES[letter]}</span>
		{/if}
	</div>
</div>

<style>
	.tile {
		container-type: inline-size;
		width: 100%;
		aspect-ratio: 1;
		-webkit-user-select: none; /* Safari doesn't know the other one */
		user-select: none;
	}
	.letter {
		--edge: var(--tile-edge);
		position: relative;
		display: grid;
		place-items: center;
		height: 100%;
		padding-bottom: 4cqi;
		border-radius: 11cqi;
		background-color: var(--tile);
		box-shadow:
			inset 0 -9cqi 0 var(--edge),
			0 3cqi 6cqi rgb(0 0 0 / 0.3);
		color: #fff;
		font: 700 66cqi/1 var(--display);
	}
	.value {
		position: absolute;
		right: 9cqi;
		bottom: 10cqi;
		font: 650 23cqi/1 var(--body);
	}
	/* narrow letters leave the corner free, wide ones move a bit to the left */
	.letter:has(.value) {
		padding-right: 8cqi;
	}
	svg {
		width: 52cqi;
		fill: #ffd361;
	}
	.joker {
		color: #ffd361;
	}
	.new {
		--edge: #853d00;
		background-color: var(--opponent);
		animation: land 0.3s ease-out;
	}
	.try {
		--edge: #153f88;
		background-color: var(--trial);
	}
	.clear {
		background: none;
		box-shadow: inset 0 0 0 6cqi var(--opponent);
		font-size: 56cqi;
		color: #2a1a00; /* squares are light also in the dark */
	}
	/* the bonus is at the right */
	.clear:has(.value) {
		padding: 6cqi 30cqi 0 0;
	}
	.wrong {
		--edge: #7d1115;
		background-color: #c4262c;
		animation: shake 0.45s;
	}
	@keyframes land {
		from {
			scale: 1.5;
			opacity: 0;
		}
	}
	@keyframes shake {
		20%,
		60% {
			translate: -8cqi;
		}
		40%,
		80% {
			translate: 8cqi;
		}
	}
</style>
