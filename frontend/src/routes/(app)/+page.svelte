<script lang="ts">
	import { goto } from '$app/navigation';
	import { api, errorText } from '#lib/api.ts';
	import DemoBoard from '#lib/components/DemoBoard.svelte';
	import LeagueTable from '#lib/components/LeagueTable.svelte';
	import NewLeagueDialog from '#lib/components/dialogs/NewLeagueDialog.svelte';
	import MiniBoard from '#lib/components/MiniBoard.svelte';
	import NotificationHelp from '#lib/components/NotificationHelp.svelte';
	import InstallGuide from '#lib/components/InstallGuide.svelte';
	import { installation } from '#lib/install.svelte.ts';
	import { notifications } from '#lib/notifications.svelte.ts';
	import { server } from '#lib/connection.svelte.ts';
	import { LEVELS, playerName } from '#lib/text.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { Difficulty } from '#lib/types.ts';
	import { keepFresh } from '#lib/fresh.ts';
	import { onMount } from 'svelte';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();

	onMount(keepFresh);

	/** Running games shown before "show all". Games with people are always there. */
	const SHOWN = 3;
	const games = $derived([...data.ended, ...data.running]);
	const people = $derived(data.running.filter((game) => game.difficulty === null).length);
	const shown = $derived(games.slice(0, data.ended.length + Math.max(SHOWN, people)));
	const OUTCOMES = { won: 'Výhra', lost: 'Prohra', draw: 'Remíza' };
	let starting = $state(false);
	let naming = $state(false);
	const signedIn = $derived(Boolean(data.user?.email));
	const disabled = $derived(starting || !server.reachable);

	async function start(open: () => Promise<string>) {
		starting = true;
		try {
			await goto(await open());
		} catch (error) {
			showToast(errorText(error), 'error');
		} finally {
			starting = false;
		}
	}

	const playComputer = (difficulty: Difficulty) =>
		start(async () => `/hra/${(await api.startComputerGame(difficulty)).id}`);
	const invite = () => start(async () => `/pozvanka/${(await api.invite()).code}`);
</script>

<svelte:head><title>Slovosled – slovní hra v češtině</title></svelte:head>

{#snippet current()}
	<section>
		<h2>Rozehrané hry</h2>
		<ul class="running">
			{#each shown as game (game.id)}
				<li>
					<a href="/hra/{game.id}">
						<span class="mini"><MiniBoard moves={game.moves} /></span>
						<span class="who">
							<b>{playerName(game.opponent)}</b>
							<span>
								{game.me.score} : {game.opponent.score}
								{#if game.league}<i>{game.league.name}</i>{/if}
							</span>
						</span>
						{#if game.result}
							<b class={game.result.outcome}>{OUTCOMES[game.result.outcome]}</b>
						{:else}
							<span class={['turn', { mine: game.yourTurn }]}>
								{game.yourTurn ? 'Jsi na tahu' : 'Hraje soupeř'}
							</span>
						{/if}
					</a>
				</li>
			{/each}
		</ul>
		{#if games.length > shown.length}
			<a href="/seznam-her">Všechny rozehrané ({data.running.length})</a>
		{/if}
	</section>
{/snippet}

<main class={{ landing: !signedIn, busy: games.length || data.leagues.length }}>
	{#if !server.reachable}
		<p class="outage">
			{navigator.onLine ? 'Server teď není dostupný.' : 'Chybí připojení k internetu.'}
			Až se vrátí, tlačítka se sama zapnou.
		</p>
	{/if}

	{#if !signedIn}
		<div class="intro">
			<h1>Slovní hra v&nbsp;češtině</h1>
			<p>
				Hraj s&nbsp;kamarády klidně jeden tah denně, nebo proti počítači. Po hře uvidíš, co šlo
				zahrát líp.
			</p>
			{#if server.reachable}
				<a class="button primary" href="/registrace">Založit účet</a>
			{/if}
			{#if data.user}
				<p class="soft">Hry, které máš v tomhle prohlížeči rozehrané bez účtu, ti zůstanou.</p>
			{/if}
		</div>
		<div class="board"><DemoBoard /></div>
		<p class="soft">
			Bakalářská práce <a href="https://michal-pavlicek.cz">Michala Pavlíčka</a>, VUT FIT v Brně.
		</p>
	{:else}
		{#if games.length || data.leagues.length}
			<div class="current">
				{#if games.length}{@render current()}{/if}
				{#each data.leagues as league (league.id)}
					<section>
						<h2>Liga {league.name}</h2>
						<a class="league" href="/liga/{league.id}">
							<LeagueTable players={league.players} />
							<span>{league.players.length === 1 ? 'Pozvat hráče' : 'Všechny hry ligy'}</span>
						</a>
					</section>
				{/each}
			</div>
		{/if}

		<div class="new">
			<section>
				<h2>Nová hra s lidmi</h2>
				<div class="people">
					<button class="button primary" {disabled} onclick={invite}>Pozvat kamaráda</button>
					<button class="button" {disabled} onclick={() => start(async () => '/hledani-hry')}>
						Najít soupeře
					</button>
					<button class="button wide" {disabled} onclick={() => (naming = true)}>
						Založit ligu
					</button>
				</div>
			</section>

			<section>
				<h2>Proti počítači</h2>
				<div class="levels">
					{#each LEVELS as level, index (level.difficulty)}
						<button {disabled} onclick={() => playComputer(level.difficulty)}>
							<span class="strength" aria-hidden="true">
								{#each LEVELS as { difficulty }, i (difficulty)}
									<i class={{ on: i <= index }}></i>
								{/each}
							</span>
							{level.name}
						</button>
					{/each}
				</div>
			</section>

			{#if notifications.status === 'off' || notifications.step}
				<section>
					{#if notifications.status === 'off'}
						<div class="offer">
							<p>Dáme ti vědět, až soupeř zahraje.</p>
							<button class="button" onclick={() => notifications.enable()}>
								Zapnout upozornění
							</button>
						</div>
					{/if}
					<NotificationHelp />
				</section>
			{/if}
			{#if installation.way || installation.done}
				<details>
					<summary>Přidat Slovosled do telefonu</summary>
					<InstallGuide />
				</details>
			{/if}
		</div>
	{/if}
</main>

{#if naming}<NewLeagueDialog onclose={() => (naming = false)} />{/if}

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 30rem);
		justify-content: center;
		align-items: start;
		gap: 2.2rem clamp(32px, 5vw, 72px);
		padding: clamp(24px, 6vh, 64px) 16px 48px;
	}
	section,
	.new {
		display: grid;
		gap: 0.8rem;
	}
	.new {
		gap: 2.2rem;
	}
	.outage {
		grid-column: 1 / -1;
		padding: 0.7rem 1rem;
		border-radius: var(--radius);
		background-color: color-mix(in oklab, var(--surface), var(--bad) 16%);
		font-weight: 600;
	}
	.soft {
		color: var(--ink-soft);
		font-size: 0.9rem;
	}

	.intro {
		display: grid;
		justify-items: start;
		gap: 1.1rem;
	}
	.intro h1 {
		font-size: clamp(2.6rem, 1.6rem + 4vw, 4.4rem);
	}
	.intro p:not(.soft) {
		max-width: 26rem;
		font-size: 1.1rem;
	}

	.running {
		display: grid;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.running a {
		display: grid;
		grid-template-columns: 64px minmax(0, 1fr) auto;
		align-items: center;
		gap: 0.9rem;
		padding: 8px 12px 8px 8px;
		border-radius: 14px;
		background-color: var(--surface);
		color: inherit;
		text-decoration: none;
	}
	.running a:hover {
		background-color: color-mix(in oklab, var(--surface), var(--tile) 8%);
	}
	.who {
		display: grid;
		line-height: 1.35;
	}
	.who b {
		overflow: hidden;
		font-size: 1.1rem;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.who span {
		color: var(--ink-soft);
		font-variant-numeric: tabular-nums;
	}
	.turn {
		color: var(--ink-soft);
		font-size: 0.9rem;
	}
	.won {
		color: var(--me);
	}
	.lost {
		color: var(--bad);
	}
	.mine {
		padding: 0.25rem 0.7rem;
		border-radius: 8px;
		background-color: var(--play);
		color: var(--play-ink);
		font-weight: 700;
	}

	.current {
		display: grid;
		gap: 2.2rem;
	}
	.league {
		display: grid;
		gap: 0.5rem;
		padding: 12px 14px;
		border-radius: 14px;
		background-color: var(--surface);
		color: inherit;
		text-decoration: none;
	}
	.league:hover {
		background-color: color-mix(in oklab, var(--surface), var(--tile) 8%);
	}
	.league > span {
		color: var(--link);
		font-size: 0.95rem;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	h2 {
		overflow-wrap: anywhere;
	}
	.who i {
		margin-left: 0.5em;
		font-size: 0.9rem;
		font-style: normal;
	}
	.wide {
		grid-column: 1 / -1;
	}

	.people {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 8px;
	}
	.people .button {
		min-height: 54px;
		padding-inline: 0.5em;
	}

	.levels {
		display: grid;
		grid-template-columns: repeat(5, minmax(0, 1fr));
		gap: 6px;
	}
	.levels button {
		display: grid;
		justify-items: center;
		gap: 0.5rem;
		padding: 0.8rem 0 0.7rem;
		border: 0;
		border-radius: var(--radius);
		background-color: var(--surface);
		font-size: clamp(0.8rem, 3.6vw, 0.95rem);
		font-weight: 600;
		transition: background-color 0.12s;
	}
	.levels button:hover:not(:disabled) {
		background-color: var(--soft);
	}
	.levels button:active:not(:disabled) {
		scale: 0.97;
	}
	.levels button:disabled {
		opacity: 0.45;
	}
	.strength {
		display: flex;
		align-items: end;
		gap: 2px;
		height: 22px;
	}
	.strength i {
		width: 5px;
		height: 6px;
		border-radius: 1.5px;
		background-color: var(--soft);
	}
	.strength i:nth-child(2) {
		height: 10px;
	}
	.strength i:nth-child(3) {
		height: 14px;
	}
	.strength i:nth-child(4) {
		height: 18px;
	}
	.strength i:nth-child(5) {
		height: 22px;
	}
	.strength .on {
		background-color: var(--me);
	}

	.offer {
		display: grid;
		gap: 0.8rem;
		grid-template-columns: 1fr auto;
		align-items: center;
		color: var(--ink-soft);
		font-size: 0.95rem;
	}
	summary {
		margin-bottom: 0.8rem;
		color: var(--link);
	}
	@media (min-width: 900px) {
		.busy {
			grid-template-columns: repeat(2, minmax(0, 28rem));
		}
		.landing {
			grid-template-columns: minmax(0, 28rem) minmax(0, min(50vw, 100svh - var(--topbar) - 110px));
			align-items: center;
			padding-block: 28px;
		}
	}
</style>
