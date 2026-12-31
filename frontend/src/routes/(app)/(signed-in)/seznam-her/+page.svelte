<script lang="ts">
	import MiniBoard from '#lib/components/MiniBoard.svelte';
	import { count, plainWord, playerName } from '#lib/text.ts';
	import { byUrgency } from '#lib/game/order.ts';
	import { keepFresh } from '#lib/fresh.ts';
	import { onMount } from 'svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	onMount(keepFresh);

	const OUTCOMES = { won: 'Výhra', lost: 'Prohra', draw: 'Remíza' };
	const date = new Intl.DateTimeFormat('cs', { day: 'numeric', month: 'long', year: 'numeric' });

	const running = $derived(data.games.filter((game) => !game.result).toSorted(byUrgency));
	const finished = $derived(data.games.filter((game) => game.result));
	const won = $derived(finished.filter((game) => game.result?.outcome === 'won').length);
	const bestMove = $derived(
		data.games
			.flatMap((game) => game.moves)
			.filter((move) => move.type === 'play' && move.mine)
			.map((move) => (move.type === 'play' ? move : null)!)
			.reduce<{ word: string; points: number } | null>(
				(best, move) => (best && best.points >= move.points ? best : move),
				null
			)
	);
</script>

<svelte:head><title>Moje hry – Slovosled</title></svelte:head>

{#snippet list(games: typeof data.games)}
	<ul>
		{#each games as game (game.id)}
			<li>
				<a href="{game.result ? '/analyza-hry' : '/hra'}/{game.id}">
					<MiniBoard moves={game.moves} />
					<span class="line">
						<b class={game.result?.outcome}>
							{#if game.result}
								{OUTCOMES[game.result.outcome]}
							{:else}
								{game.yourTurn ? 'Jsi na tahu' : 'Hraje soupeř'}
							{/if}
						</b>
						<b class="score">{game.me.score} : {game.opponent.score}</b>
					</span>
					<span class="line soft">
						<span class="name">{playerName(game.opponent)}</span>
						<span>{date.format(game.createdAt * 1000)}</span>
					</span>
				</a>
			</li>
		{/each}
	</ul>
{/snippet}

<main>
	<header>
		<h1>Moje hry</h1>
		{#if finished.length}
			<p>
				{count(finished.length, 'dohraná hra', 'dohrané hry', 'dohraných her')}, z toho
				{count(won, 'výhra', 'výhry', 'výher')}.
				{#if bestMove}
					Nejlepší tah: <b>{plainWord(bestMove.word)}</b> za {bestMove.points}.
				{/if}
			</p>
		{/if}
	</header>

	{#if data.games.length === 0}
		<div class="empty">
			<p>Tady najdeš rozehrané hry a rozbory těch dohraných.</p>
			<a class="button primary" href="/">Začít první hru</a>
		</div>
	{/if}
	{#if running.length}
		<h2>Rozehrané</h2>
		{@render list(running)}
	{/if}
	{#if finished.length}
		<h2>Dohrané</h2>
		{@render list(finished)}
	{/if}
</main>

<style>
	main {
		display: grid;
		gap: 1rem;
		max-width: 1180px;
		margin-inline: auto;
		padding: 32px 20px 48px;
	}
	header {
		margin-bottom: 0.6rem;
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 22px;
		margin: 0 0 1.4rem;
		padding: 0;
		list-style: none;
	}
	li a {
		display: grid;
		gap: 2px;
		color: inherit;
		text-decoration: none;
		transition: translate 0.12s;
	}
	li a:hover {
		translate: 0 -4px;
	}
	.line {
		display: flex;
		justify-content: space-between;
		gap: 0.6rem;
	}
	.line:first-of-type {
		margin-top: 8px;
	}
	.score {
		font-variant-numeric: tabular-nums;
	}
	.won {
		color: var(--link);
	}
	.lost {
		color: var(--error);
	}
	.soft {
		color: var(--ink-soft);
		font-size: 0.88rem;
	}
	.name {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.empty {
		display: grid;
		justify-items: start;
		gap: 1rem;
	}
	@media (max-width: 560px) {
		ul {
			grid-template-columns: 1fr 1fr;
			gap: 16px 12px;
		}
		.soft {
			display: grid;
		}
	}
</style>
