<script lang="ts">
	// A league: the table and games for its players, an invitation for the others
	import { goto, refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import { api, errorText } from '#lib/api.ts';
	import ConfirmDialog from '#lib/components/dialogs/ConfirmDialog.svelte';
	import JoinSteps from '#lib/components/JoinSteps.svelte';
	import LeagueTable from '#lib/components/LeagueTable.svelte';
	import ShareLink from '#lib/components/ShareLink.svelte';
	import { keepFresh } from '#lib/fresh.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { Match } from '#lib/types.ts';
	import { onMount } from 'svelte';
	import type { PageProps } from './$types';

	let { data, params }: PageProps = $props();

	onMount(keepFresh);

	const league = $derived(data.league);
	const alone = $derived(league.players.length === 1);
	const link = $derived(page.url.origin + page.url.pathname);
	let leaving = $state(false);

	/** The player first. */
	const sides = (match: Match) => match.players.toSorted((a, b) => Number(b.me) - Number(a.me));
	const active = (match: Match) => match.players.find((side) => side.active);
	/** First those where the player is on turn, then their other games. */
	const running = $derived.by(() => {
		const rank = (match: Match) => (active(match)?.me ? 0 : match.id ? 1 : 2);
		return league.running.toSorted((a, b) => rank(a) - rank(b));
	});

	async function join() {
		try {
			await api.joinLeague(params.id);
			await refreshAll();
		} catch (error) {
			showToast(errorText(error), 'error');
		}
	}

	async function leave() {
		try {
			await api.leaveLeague(params.id);
			await goto('/');
		} catch (error) {
			showToast(errorText(error), 'error');
		}
	}
</script>

<svelte:head>
	<title>{league.member ? 'Liga' : 'Pozvánka do ligy'} {league.name} – Slovosled</title>
</svelte:head>

{#snippet row(match: Match)}
	{const [first, second] = $derived(sides(match))}
	<span class="who">
		<b>{first!.nickname} – {second!.nickname}</b>
		<span>{first!.score} : {second!.score}</span>
	</span>
{/snippet}

{#snippet share()}
	<ShareLink {link} text="Pojď do naší ligy ve Slovosledu:" label="Odkaz do ligy" />
{/snippet}

{#if !league.member}
	<main class="invited">
		<h1>{league.name}</h1>
		<p>
			{#if league.players.length}
				Liga, kterou hrají: <b>{league.players.map((player) => player.nickname).join(', ')}</b>
			{:else}
				V téhle lize teď nikdo nehraje.
			{/if}
		</p>
		<JoinSteps
			text="S každým budeš mít rozehranou jednu hru. Když skončí, začne sama další. Na tah může být třeba týden."
			labels={{
				join: 'Přidat se',
				notify: 'Zapnout upozornění a přidat se',
				silent: 'Přidat se bez upozornění'
			}}
			onjoin={join}
		/>
	</main>
{:else}
	<main>
		<h1>{league.name}</h1>
		<div>
			{#if alone}
				<section>
					<h2>Pozvi ostatní</h2>
					<p>Pošli všem stejný odkaz. Kdo ho otevře a přidá se, má hned hru s každým.</p>
					{@render share()}
				</section>
			{:else}
				<section>
					<h2>Tabulka</h2>
					<div class="table"><LeagueTable players={league.players} /></div>
				</section>
				<details>
					<summary>Přidat dalšího hráče</summary>
					<div class="share">{@render share()}</div>
				</details>
			{/if}
		</div>

		<div>
			{#if running.length}
				<section>
					<h2>Rozehrané</h2>
					<ul class="running">
						{#each running as match, index (match.id ?? index)}
							{const turn = $derived(active(match))}
							<li>
								<svelte:element
									this={match.id ? 'a' : 'div'}
									class="match"
									href={match.id ? `/hra/${match.id}` : undefined}
								>
									{@render row(match)}
									{#if turn?.me}
										<span class="mine">Jsi na tahu</span>
									{:else}
										<span class="soft">Hraje {turn?.nickname}</span>
									{/if}
								</svelte:element>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
			{#if league.finished.length}
				<section>
					<h2>Poslední výsledky</h2>
					<ul class="finished">
						{#each league.finished as match, index (match.id ?? index)}
							{const winner = $derived(active(match))}
							<li>
								<svelte:element
									this={match.id ? 'a' : 'div'}
									class="match"
									href={match.id ? `/analyza-hry/${match.id}` : undefined}
								>
									{@render row(match)}
									{#if !winner}
										<span class="soft">Remíza</span>
									{:else if match.id}
										<b class={winner.me ? 'won' : 'lost'}>{winner.me ? 'Výhra' : 'Prohra'}</b>
									{:else}
										<span class="soft">Výhra: {winner.nickname}</span>
									{/if}
								</svelte:element>
							</li>
						{/each}
					</ul>
				</section>
			{/if}
		</div>
		<button class="leave" onclick={() => (leaving = true)}>Opustit ligu</button>
	</main>
{/if}

{#if leaving}
	<ConfirmDialog
		title="Opustit ligu?"
		text="Rozehrané hry půjdou dohrát, ale další už nezačnou a v tabulce nebudeš. Vrátit se můžeš odkazem."
		confirm="Opustit ligu"
		cancel="Zůstat"
		danger
		onconfirm={leave}
		onclose={() => (leaving = false)}
	/>
{/if}

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 30rem);
		justify-content: center;
		align-items: start;
		gap: 1.6rem clamp(32px, 5vw, 72px);
		padding: 28px 16px 48px;
	}
	main > div {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 2rem;
	}
	section {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.8rem;
	}
	.invited {
		grid-template-columns: minmax(0, 1fr);
		justify-items: center;
		align-content: center;
		gap: 1.1rem;
		min-height: calc(100svh - var(--topbar));
		text-align: center;
	}
	h1,
	.invited p {
		max-width: 100%;
		overflow-wrap: anywhere;
	}
	.table {
		padding: 12px 14px 8px;
		border-radius: 14px;
		background-color: var(--surface);
	}
	.share {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.8rem;
		margin-top: 0.8rem;
	}
	summary,
	.leave {
		color: var(--link);
	}
	.leave {
		justify-self: start;
		padding: 0.4rem 0;
		border: 0;
		background: none;
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
	ul {
		display: grid;
		gap: 8px;
		margin: 0;
		padding: 0;
		list-style: none;
	}
	.match {
		display: grid;
		grid-template-columns: minmax(0, 1fr) auto;
		align-items: center;
		gap: 0.9rem;
		padding: 10px 14px;
		border-radius: 14px;
		background-color: var(--surface);
		color: inherit;
		text-decoration: none;
	}
	a.match:hover {
		background-color: color-mix(in oklab, var(--surface), var(--tile) 8%);
	}
	.who {
		display: grid;
		line-height: 1.35;
	}
	.who b {
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.who span,
	.soft {
		color: var(--ink-soft);
		font-variant-numeric: tabular-nums;
	}
	.soft {
		max-width: 9rem;
		overflow: hidden;
		font-size: 0.9rem;
		text-overflow: ellipsis;
		white-space: nowrap;
	}
	.mine {
		padding: 0.25rem 0.7rem;
		border-radius: 8px;
		background-color: var(--play);
		color: var(--play-ink);
		font-size: 0.9rem;
		font-weight: 700;
	}
	.won {
		color: var(--me);
	}
	.lost {
		color: var(--bad);
	}
	@media (min-width: 900px) {
		main:not(.invited) {
			grid-template-columns: repeat(2, minmax(0, 28rem));
		}
		main:not(.invited) h1 {
			grid-column: 1 / -1;
		}
	}
</style>
