<script lang="ts">
	// The score. On a phone it takes the place of the header of the page.
	import { playerName } from '#lib/text.ts';
	import type { Side } from '#lib/types.ts';
	import Icon from './Icon.svelte';

	type Player = Side & { active: boolean; gain?: number | null; tag?: string };
	type Props = {
		me: Player;
		opponent: Player;
		/** Animates the second player while they are on turn. */
		thinking?: boolean;
		/** Where the arrow on a phone leads. */
		back?: string;
	};
	/** `tag` says why a player is highlighted. */
	let { me, opponent, thinking = false, back }: Props = $props();
</script>

{#snippet player(side: Player, id: 'me' | 'opponent')}
	<div class={['player', id, { active: side.active }]}>
		<span class="name">{playerName(side)}</span>
		<span class="note">
			{#if side.active && thinking && id === 'opponent'}
				<span class="dots" role="img" aria-label="přemýšlí"><i></i><i></i><i></i></span>
			{:else if side.active && thinking}
				na tahu
			{:else}
				{side.tag}
				{side.gain ? `+${side.gain}` : ''}
			{/if}
		</span>
		<span class="score" data-testid="score-{id}">{side.score}</span>
	</div>
{/snippet}

<div class={['scoreboard', { back }]}>
	{#if back}<a href={back} aria-label="Zpět"><Icon name="previous" /></a>{/if}
	{@render player(me, 'me')}
	{@render player(opponent, 'opponent')}
</div>

<style>
	.scoreboard {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 4px;
		padding: 5px;
		border-radius: 14px;
		background-color: var(--tile);
		color: #fff;
	}
	a {
		display: none;
		place-items: center;
		width: 40px;
		color: inherit;
	}
	/* the scores are next to each other in the middle */
	.player {
		--color: #167b13;
		display: grid;
		grid-template: 'name score' auto 'note score' 1.15rem / minmax(0, 1fr) auto;
		align-items: center;
		column-gap: 0.5rem;
		min-width: 0;
		padding: 0.35rem 0.8rem;
		border-radius: 10px;
	}
	.opponent {
		--color: #b45300;
		grid-template: 'score name' auto 'score note' 1.15rem / auto minmax(0, 1fr);
		text-align: right;
	}
	.active {
		background-color: #fff; /* also in the dark, whose turn it is has to be clear */
		color: #14291a;
	}
	.name {
		grid-area: name;
		overflow: hidden;
		font-weight: 700;
		line-height: 1.3;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.note {
		grid-area: note;
		overflow: hidden;
		font-size: 0.85rem;
		font-weight: 600;
		line-height: 1.15rem;
		white-space: nowrap;
	}
	.active :is(.name, .note) {
		color: var(--color);
	}
	.score {
		grid-area: score;
		font: 800 2.3rem/1 var(--display);
		font-variant-numeric: lining-nums tabular-nums;
		translate: 0 0.06em;
	}
	.dots i {
		display: inline-block;
		width: 7px;
		height: 7px;
		margin-left: 4px;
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
			translate: 0 -3px;
		}
	}
	@media (max-width: 899px) and (max-aspect-ratio: 5/4), (max-width: 639px) {
		.back {
			border-radius: 0;
			grid-template-columns: auto 1fr 1fr;
			padding-left: 0;
		}
		a {
			display: grid;
		}
		.player {
			padding: 0.2rem 0.6rem;
		}
		.score {
			font-size: 1.9rem;
		}
	}
</style>
