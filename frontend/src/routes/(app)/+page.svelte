<script lang="ts">
	import { goto } from '$app/navigation';
	import { registration } from '#lib/account.ts';
	import { api, errorText } from '#lib/api.ts';
	import DemoBoard from '#lib/components/DemoBoard.svelte';
	import MiniBoard from '#lib/components/MiniBoard.svelte';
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
	const people = $derived(data.running.filter((game) => game.difficulty === null).length);
	const shown = $derived(data.running.slice(0, Math.max(SHOWN, people)));
	let starting = $state(false);
	const disabled = $derived(starting || !server.reachable);

	async function start(open: () => Promise<string>) {
		if (!data.user?.email) return goto(registration('/'));
		starting = true;
		try {
			await goto(await open());
		} catch (error) {
			showToast(errorText(error), 'error');
		} finally {
			starting = false;
		}
	}

	async function allowNotifications() {
		try {
			await notifications.enable();
		} catch (error) {
			showToast(errorText(error), 'error');
		}
	}

	const playComputer = (difficulty: Difficulty) =>
		start(async () => `/hra/${(await api.startComputerGame(difficulty)).id}`);
	const invite = () => start(async () => `/pozvanka/${(await api.invite()).code}`);
</script>

<main>
	<div class="content">
		<h1>Slovní hra v&nbsp;češtině, se vším všudy i&nbsp;s&nbsp;háčky</h1>

		{#if !server.reachable}
			<p class="outage">
				Server teď není dostupný, takže hrát zatím nejde. Až se vrátí, tlačítka se sama zapnou.
			</p>
		{/if}

		{#if data.running.length}
			<section>
				<h2>Pokračovat ve hře</h2>
				<ul class="running">
					{#each shown as game (game.id)}
						<li>
							<a href="/hra/{game.id}">
								<span class="mini"><MiniBoard moves={game.moves} /></span>
								<span>
									<b>{playerName(game.opponent)}</b>
									<small>{game.me.score} : {game.opponent.score}</small>
								</span>
								<span class={['turn', { mine: game.yourTurn }]}>
									{game.yourTurn ? 'Jsi na tahu' : 'Hraje soupeř'}
								</span>
							</a>
						</li>
					{/each}
				</ul>
				{#if data.running.length > shown.length}
					<a href="/seznam-her">Všechny rozehrané hry ({data.running.length})</a>
				{/if}
			</section>
		{/if}

		<section>
			<h2>Proti počítači</h2>
			<div class="levels">
				{#each LEVELS as level (level.difficulty)}
					<button class="button level" {disabled} onclick={() => playComputer(level.difficulty)}>
						<b>{level.name}</b>
						<span>{level.description}</span>
					</button>
				{/each}
			</div>
		</section>

		<section>
			<h2>Proti lidem</h2>
			<div class="people">
				<button class="button primary" {disabled} onclick={() => start(async () => '/hledani-hry')}>
					Najít soupeře
				</button>
				<button class="button" {disabled} onclick={invite}>Pozvat kamaráda</button>
			</div>
			<p class="soft">S kamarádem hraješ bez časového limitu, klidně jeden tah denně.</p>
		</section>

		{#if server.reachable && !data.user?.email}
			<p class="soft">
				Ke hraní potřebuješ účet: <a href="/registrace">založ si ho</a>, nebo se
				<a href="/prihlaseni">přihlas</a>.
				{#if data.user}Hry, které máš v tomhle prohlížeči rozehrané bez účtu, ti zůstanou.{/if}
			</p>
		{/if}
		{#if data.user?.email && notifications.status === 'off'}
			<section>
				<h2>Ať ti neuteče tah</h2>
				<p class="soft">Dáme ti vědět, až soupeř zahraje, i když je hra zavřená.</p>
				<button class="button" onclick={allowNotifications}>Zapnout upozornění</button>
			</section>
		{/if}
		{#if installation.way || installation.done}
			<section>
				<h2>Slovosled jako aplikace</h2>
				<InstallGuide />
			</section>
		{/if}
		<p class="soft">
			Bakalářská práce <a href="https://michal-pavlicek.cz">Michala Pavlíčka</a>, VUT FIT v Brně.
		</p>
	</div>
	<div class="board"><DemoBoard /></div>
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 30rem) minmax(0, min(54vw, 100svh - var(--topbar) - 56px));
		justify-content: center;
		align-items: center;
		gap: clamp(28px, 4vw, 72px);
		min-height: calc(100svh - var(--topbar));
		padding: 28px 24px;
	}
	.content {
		display: grid;
		gap: 1.7rem;
	}
	section {
		display: grid;
		gap: 0.6rem;
	}
	.board {
		position: sticky;
		top: 28px;
		align-self: start;
	}
	.outage {
		padding: 0.6rem 0.9rem;
		border-left: 6px solid var(--bad);
		border-radius: var(--radius);
		background-color: var(--surface);
	}
	.levels {
		display: grid;
		gap: 0.5rem;
	}
	.level {
		display: grid;
		grid-template-columns: 5.2rem 1fr;
		justify-content: start;
		text-align: left;
	}
	.level b {
		font: 700 1.25rem/1 var(--display);
	}
	.level span {
		color: var(--ink-soft);
		font-size: 0.9rem;
		font-weight: 400;
	}
	.people {
		display: grid;
		grid-template-columns: 1fr 1fr;
		gap: 0.6rem;
	}
	.running {
		display: grid;
		gap: 0.4rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.running a {
		display: grid;
		grid-template-columns: 52px 1fr auto;
		align-items: center;
		gap: 0.9rem;
		padding: 0.4rem 0.9rem 0.4rem 0.4rem;
		border-radius: var(--radius);
		background-color: var(--surface);
		color: inherit;
		text-decoration: none;
	}
	.running a:hover {
		background-color: color-mix(in oklab, var(--surface), var(--tile) 9%);
	}
	.running small {
		display: block;
		color: var(--ink-soft);
		font-variant-numeric: tabular-nums;
	}
	.turn {
		color: var(--ink-soft);
		font-size: 0.9rem;
	}
	.mine {
		color: var(--link);
		font-weight: 700;
	}
	.soft {
		color: var(--ink-soft);
		font-size: 0.9rem;
	}
	@media (max-width: 899px) {
		main {
			grid-template-columns: minmax(0, 34rem);
			padding: 24px 14px;
		}
		.board {
			position: static;
		}
	}
</style>
