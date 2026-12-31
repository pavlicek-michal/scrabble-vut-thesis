<script lang="ts">
	// An invitation to a game without a time limit: the link to send, or an offer to play
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ensureUser } from '#lib/account.ts';
	import { api, errorText } from '#lib/api.ts';
	import Icon from '#lib/components/Icon.svelte';
	import TileWord from '#lib/components/TileWord.svelte';
	import { playSound } from '#lib/sound.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { PageProps } from './$types';

	let { data, params }: PageProps = $props();

	const CHECK_EVERY = 4000;
	const link = $derived(page.url.origin + page.url.pathname);
	let copied = $state(false);
	let starting = $state(false);

	const open = (gameId: string) => goto(`/hra/${gameId}`, { replace: true });

	// the game opens by itself for those who wait here
	$effect(() => {
		if (!data.invitation.mine) return;
		const code = params.kod;
		let left = false;
		const timer = setInterval(async () => {
			const invitation = await api.invitation(code, fetch).catch(() => null);
			if (left || !invitation?.gameId) return;
			left = true;
			clearInterval(timer);
			playSound('turn');
			void open(invitation.gameId);
		}, CHECK_EVERY);
		return () => {
			left = true;
			clearInterval(timer);
		};
	});

	async function copy() {
		await navigator.clipboard.writeText(link);
		copied = true;
		setTimeout(() => (copied = false), 2000);
	}

	async function accept() {
		starting = true;
		try {
			await ensureUser();
			await open((await api.acceptInvitation(params.kod)).gameId);
		} catch (error) {
			showToast(errorText(error), 'error');
		} finally {
			starting = false;
		}
	}
</script>

<svelte:head><title>Pozvánka – Slovosled</title></svelte:head>

<main>
	<div class="tiles"><TileWord word="POZVÁNKA" size="min(4.2rem, 11vw)" /></div>
	{#if data.invitation.mine}
		<h1>Pošli kamarádovi odkaz</h1>
		<p>
			Hra začne, až ho otevře. Účet k tomu nepotřebuje. Čekat tu nemusíš, hru pak najdeš v
			<a href="/seznam-her">Moje hry</a>.
		</p>
		<div class="link">
			<input
				readonly
				value={link}
				aria-label="Odkaz na hru"
				onfocus={(e) => e.currentTarget.select()}
			/>
			<button class="button primary" onclick={copy}>
				<Icon name={copied ? 'check' : 'copy'} />{copied ? 'Zkopírováno' : 'Zkopírovat'}
			</button>
		</div>
		<p class="soft">Bez časového limitu: na tah může být třeba týden.</p>
	{:else if data.invitation.accepted}
		<h1>Tuhle pozvánku už někdo přijal</h1>
		<p>Jestli to byla tvoje hra, otevři ji ve stejném prohlížeči nebo se přihlas ke svému účtu.</p>
		<a class="button" href="/">Hlavní stránka</a>
	{:else}
		<h1>{data.invitation.from} tě zve ke hře</h1>
		<p>Bez časového limitu: na tah může být třeba týden. Stejný odkaz tě vždycky vrátí do hry.</p>
		<button class="button primary" onclick={accept} disabled={starting}>Začít hru</button>
		{#if !data.user?.email}
			<p class="soft">
				Bez účtu zůstane hra jen v tomhle prohlížeči. S <a href="/registrace">účtem</a> ji otevřeš odkudkoli.
			</p>
		{/if}
	{/if}
</main>

<style>
	main {
		display: grid;
		grid-template-columns: minmax(0, 1fr); /* never wider than the screen */
		justify-items: center;
		align-content: center;
		gap: 1.1rem;
		min-height: calc(100svh - var(--topbar));
		padding: 24px 16px;
		text-align: center;
	}
	p {
		max-width: 34rem;
	}
	.tiles {
		margin-bottom: 1rem;
	}
	.link {
		display: flex;
		gap: 8px;
		width: min(100%, 34rem);
	}
	.link input {
		flex: 1;
		min-width: 0;
		height: 46px;
		padding-inline: 0.8em;
		border: 1px solid var(--line);
		border-radius: var(--radius);
		background-color: var(--surface);
	}
	.soft {
		color: var(--ink-soft);
	}
</style>
