<script lang="ts">
	import MiniBoard from '#lib/components/MiniBoard.svelte';
	import { playerName } from '#lib/text.ts';
	import { byUrgency } from '#lib/game/order.ts';
	import { keepFresh } from '#lib/fresh.ts';
	import { onMount } from 'svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	onMount(keepFresh);

	const OUTCOMES = { won: 'Výhra', lost: 'Prohra', draw: 'Remíza' };
	const date = new Intl.DateTimeFormat('cs', { day: 'numeric', month: 'numeric' });

	const running = $derived(data.games.filter((game) => !game.result).toSorted(byUrgency));
	const finished = $derived(data.games.filter((game) => game.result));
</script>

<svelte:head><title>Moje hry – Slovosled</title></svelte:head>

{#snippet list(games: typeof data.games)}
	<ul>
		{#each games as game (game.id)}
			<li>
				<a href="{game.result ? '/analyza-hry' : '/hra'}/{game.id}">
					<MiniBoard moves={game.moves} />
					<span class="line">
						<b class={game.result?.outcome ?? (game.yourTurn ? 'turn' : 'waiting')}>
							{#if game.result}
								{OUTCOMES[game.result.outcome]}
							{:else}
								{game.yourTurn ? 'Na tahu' : 'Hraje soupeř'}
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
	<h1>Moje hry</h1>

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
		padding: 28px 16px 48px;
	}
	ul {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(210px, 1fr));
		gap: 14px;
		margin: 0 0 1.4rem;
		padding: 0;
		list-style: none;
	}
	li a {
		display: grid;
		gap: 2px;
		padding: 8px 8px 10px;
		border-radius: 14px;
		background-color: var(--surface);
		color: inherit;
		text-decoration: none;
	}
	li a:hover {
		background-color: color-mix(in oklab, var(--surface), var(--tile) 8%);
	}
	.line {
		padding-inline: 4px;
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.6rem;
	}
	.line:first-of-type {
		margin-top: 8px;
	}
	.line > * {
		white-space: nowrap;
	}
	.score {
		font-variant-numeric: tabular-nums;
	}
	.turn {
		padding-inline: 0.5em;
		border-radius: 6px;
		background-color: var(--play);
		color: var(--play-ink);
	}
	.waiting {
		color: var(--ink-soft);
		font-weight: 400;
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
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 10px;
		}
		.line {
			gap: 0.3rem;
			padding-inline: 2px;
			font-size: 0.88rem;
		}
	}
</style>
