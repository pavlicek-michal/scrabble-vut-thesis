<script lang="ts">
	// An invitation to a game without a time limit: the link to send, or an offer to play
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { signIn } from '#lib/account.ts';
	import { api, errorText } from '#lib/api.ts';
	import JoinSteps from '#lib/components/JoinSteps.svelte';
	import ShareLink from '#lib/components/ShareLink.svelte';
	import TileWord from '#lib/components/TileWord.svelte';
	import { LETTER_VALUES } from '#lib/game/rules.ts';
	import { finishInvitation } from '#lib/invitation.ts';
	import { playSound } from '#lib/sound.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { PageProps } from './$types';

	let { data, params }: PageProps = $props();

	/** The name of the friend in tiles, if there are tiles for it. */
	const spelled = $derived.by(() => {
		const name = data.invitation.from.toUpperCase();
		const possible = name.length <= 10 && [...name].every((letter) => letter in LETTER_VALUES);
		return possible ? name : null;
	});

	const CHECK_EVERY = 4000;
	const link = $derived(page.url.origin + page.url.pathname);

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

	async function accept() {
		try {
			const { gameId } = await api.acceptInvitation(params.kod);
			finishInvitation(params.kod);
			await open(gameId);
		} catch (error) {
			showToast(errorText(error), 'error');
		}
	}
</script>

<svelte:head>
	<title>{data.invitation.mine ? 'Pozvánka' : `${data.invitation.from} tě zve`} – Slovosled</title>
</svelte:head>

<main>
	{#if data.invitation.mine}
		<h1>Pošli kamarádovi odkaz</h1>
		<p>Hra začne, až ho otevře. Čekat tu nemusíš. Na tah může být třeba týden.</p>
		<ShareLink {link} text="Zahraj si se mnou Slovosled:" label="Odkaz na hru" />
	{:else if data.invitation.accepted}
		<h1>Tuhle pozvánku už někdo přijal</h1>
		{#if data.user?.email}
			<p>Popros o novou, jedna je vždycky jen pro jednoho.</p>
			<a class="button" href="/">Hlavní stránka</a>
		{:else}
			<p>Hraješ ji ty? Přihlas se a hra se otevře.</p>
			<a class="button primary" href={signIn(page.url.pathname)}>Přihlásit se</a>
		{/if}
	{:else}
		<h1>
			{#if spelled}
				<TileWord word={spelled} size="min(4.2rem, {80 / spelled.length}vw)" />
			{:else}
				{data.invitation.from}
			{/if}
			<span>tě zve ke hře</span>
		</h1>
		<JoinSteps
			text="Na tah může být třeba týden."
			labels={{
				join: 'Začít hru',
				notify: 'Zapnout upozornění a hrát',
				silent: 'Hrát bez upozornění'
			}}
			onjoin={accept}
		/>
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
	h1 {
		display: flex;
		flex-wrap: wrap;
		justify-content: center;
		gap: 0.6rem 0.3em;
	}
	h1:has(:global(.word)) {
		flex-direction: column;
		align-items: center;
	}
</style>
