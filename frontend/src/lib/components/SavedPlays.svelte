<script lang="ts">
	// Words that the player has put aside while looking for a better one
	import { moveTiles } from '#lib/game/motion.ts';
	import { key } from '#lib/game/rules.ts';
	import type { GameSession, SavedPlay } from '#lib/game/session.svelte.ts';
	import Icon from './Icon.svelte';

	type Props = {
		session: GameSession;
		/** Called with the squares of the word under the mouse. */
		onmark: (squares: number[]) => void;
		/** A word is going to the board. */
		onlay: () => void;
	};
	let { session, onmark, onlay }: Props = $props();

	const squares = ({ tiles }: SavedPlay) => tiles.map((tile) => key(tile.row, tile.col));

	function choose(play: SavedPlay) {
		onlay();
		onmark([]);
		void moveTiles(() => {
			if (session.laidPlay === play) session.takeBackAll();
			else session.layPlay(play.tiles);
		});
	}

	function forget(play: SavedPlay) {
		onmark([]);
		session.forgetPlay(play);
	}
</script>

{#if session.plays.length}
	<section>
		<h2>Uložená slova</h2>
		<ul>
			{#each session.plays as play (play.tiles)}
				<li
					class={{ laid: session.laidPlay === play }}
					onpointerenter={() => onmark(squares(play))}
					onpointerleave={() => onmark([])}
				>
					<button
						class="play"
						aria-pressed={session.laidPlay === play}
						disabled={!session.canLay}
						onclick={() => choose(play)}
					>
						<b>{play.word}</b>
						<span>{play.points}</span>
					</button>
					<button class="forget" aria-label="Zahodit {play.word}" onclick={() => forget(play)}>
						<Icon name="close" />
					</button>
				</li>
			{/each}
		</ul>
	</section>
{/if}

<style>
	section {
		display: flex;
		flex: none;
		flex-direction: column;
		max-height: 40%;
		overflow: hidden;
		border-radius: 14px;
		background-color: var(--surface);
	}
	h2 {
		padding: 0.5rem 0.9rem 0.3rem;
		font: 600 0.9rem var(--body);
		color: var(--ink-soft);
	}
	ul {
		margin: 0;
		padding: 0;
		overflow-y: auto;
		list-style: none;
		scrollbar-width: thin;
	}
	li {
		display: flex;
		border-top: 1px solid var(--line);
	}
	li:hover {
		background-color: color-mix(in oklab, var(--surface), var(--trial) 22%);
	}
	button {
		border: 0;
		background: none;
		color: inherit;
	}
	button:focus-visible {
		outline-offset: -3px; /* the list would cut it off */
	}
	.play {
		display: flex;
		flex: 1;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.5rem;
		min-width: 0;
		padding: 0.35rem 0.3rem 0.35rem 0.9rem;
		text-align: left;
	}
	@media (pointer: coarse) {
		.play {
			padding-block: 0.6rem;
		}
		li .forget {
			width: 52px;
			font-size: 0.9rem;
		}
	}
	b {
		overflow: hidden;
		font: 700 1.1rem var(--display);
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	span {
		font-weight: 700;
		font-variant-numeric: tabular-nums;
	}
	.forget {
		display: grid;
		place-items: center;
		width: 40px;
		padding: 0;
		color: var(--ink-soft);
		font-size: 0.75rem;
	}
	.forget:hover {
		color: var(--error);
	}
	.laid,
	.laid:hover {
		background-color: var(--trial);
		color: #fff;
	}
	.laid .forget {
		color: inherit;
	}
</style>
