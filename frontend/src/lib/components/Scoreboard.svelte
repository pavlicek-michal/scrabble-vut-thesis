<script lang="ts">
	import { playerName } from '#lib/text.ts';
	import type { Side } from '#lib/types.ts';

	type Player = Side & { active: boolean; gain?: number | null; tag?: string };
	/** `tag` says why a player is highlighted. `thinking` animates the second player while they are on turn. */
	let {
		me,
		opponent,
		thinking = false
	}: { me: Player; opponent: Player; thinking?: boolean } = $props();
</script>

{#snippet player(side: Player, id: 'me' | 'opponent')}
	<div class={['player', id, { active: side.active }]}>
		<span class="name">{playerName(side)}</span>
		{#if side.tag}<span class="tag">{side.tag}</span>{/if}
		<span class="score" data-testid="score-{id}">{side.score}</span>
		<span class="note">
			{#if side.active && thinking && id === 'opponent'}
				<span class="dots" role="img" aria-label="přemýšlí"><i></i><i></i><i></i></span>
			{:else if side.active && thinking}
				na tahu
			{:else if side.gain}
				+{side.gain}
			{/if}
		</span>
	</div>
{/snippet}

<div class="scoreboard">
	{@render player(me, 'me')}
	{@render player(opponent, 'opponent')}
</div>

<style>
	.scoreboard {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
	}
	.player {
		--color: var(--me);
		display: grid;
		grid-template: 'name name' auto 'score note' auto / auto 1fr;
		align-items: baseline;
		column-gap: 0.6rem;
		min-width: 0;
		padding: calc(0.4rem + 5px) 0.8rem 0.3rem;
		border: 2px solid var(--line);
		border-top: 3px solid var(--color);
		border-radius: var(--radius);
		background-color: var(--surface);
	}
	.opponent {
		--color: var(--them);
	}
	.active {
		padding-top: 0.4rem;
		border-color: var(--color);
		border-top-width: 8px;
	}
	.name {
		grid-area: name;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		color: var(--color);
		font-weight: 700;
	}
	.name:has(+ .tag) {
		padding-right: 4.7rem;
	}
	.tag {
		grid-area: name;
		justify-self: end;
		align-self: center;
		padding: 0 0.5em;
		border-radius: 4px;
		background-color: var(--color);
		color: var(--surface);
		font-size: 0.85rem;
		font-weight: 700;
	}
	.score {
		grid-area: score;
		font: 800 2.3rem/1.05 var(--display);
		font-variant-numeric: lining-nums tabular-nums;
	}
	.note {
		grid-area: note;
		color: var(--color);
		text-align: right;
		white-space: nowrap;
		font-weight: 600;
	}
	.dots i {
		display: inline-block;
		width: 7px;
		height: 7px;
		margin-right: 4px;
		border-radius: 50%;
		background-color: currentColor;
		animation: think 1.1s infinite ease-in-out;
	}
	.dots i:nth-child(2) {
		animation-delay: 0.15s;
	}
	.dots i:nth-child(3) {
		animation-delay: 0.3s;
	}
	@keyframes think {
		0%,
		60%,
		100% {
			opacity: 0.35;
		}
		30% {
			opacity: 1;
			translate: 0 -4px;
		}
	}
	@media (max-width: 899px) {
		.player {
			padding-bottom: 0.1rem;
		}
		.score {
			font-size: 1.8rem;
		}
	}
	/* one line, so that the board and the letters fit under it */
	@media (max-width: 899px) and (max-height: 740px) {
		.player {
			grid-template: 'name score' auto / 1fr auto;
			padding-block: calc(0.1rem + 5px) 0;
		}
		.active {
			padding-top: 0.1rem;
		}
		.score {
			font-size: 1.5rem;
		}
		.note {
			display: none;
		}
	}
</style>
