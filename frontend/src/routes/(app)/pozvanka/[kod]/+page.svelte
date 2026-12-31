<script lang="ts">
	// An invitation to a game without a time limit: the link to send, or an offer to play
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { registration, signIn } from '#lib/account.ts';
	import { api, errorText } from '#lib/api.ts';
	import Icon from '#lib/components/Icon.svelte';
	import InstallGuide from '#lib/components/InstallGuide.svelte';
	import TileWord from '#lib/components/TileWord.svelte';
	import { installation } from '#lib/install.svelte.ts';
	import { finishInvitation } from '#lib/invitation.ts';
	import { notifications } from '#lib/notifications.svelte.ts';
	import { playSound } from '#lib/sound.ts';
	import { showToast } from '#lib/toasts.svelte.ts';
	import type { PageProps } from './$types';

	let { data, params }: PageProps = $props();

	const CHECK_EVERY = 4000;
	const link = $derived(page.url.origin + page.url.pathname);
	let copied = $state(false);
	let starting = $state(false);
	/** The player doesn't want to install the app. */
	let inBrowser = $state(false);
	const installing = $derived(!inBrowser && Boolean(installation.way || installation.done));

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
		try {
			await navigator.clipboard.writeText(link);
		} catch {
			return showToast('Odkaz se nepovedlo zkopírovat. Podrž na něm prst a zkopíruj ho.', 'error');
		}
		copied = true;
		setTimeout(() => (copied = false), 2000);
	}

	/** Phones offer the apps for messages. */
	const canShare = 'share' in navigator && matchMedia('(pointer: coarse)').matches;
	async function share() {
		try {
			await navigator.share({ text: 'Zahraj si se mnou Slovosled:', url: link });
		} catch (error) {
			// closing the offer is fine
			if ((error as Error).name !== 'AbortError') await copy();
		}
	}

	async function accept(notify: boolean) {
		starting = true;
		try {
			// the game matters more than notifications
			if (notify) await notifications.enable().catch(() => {});
			const { gameId } = await api.acceptInvitation(params.kod);
			finishInvitation(params.kod);
			await open(gameId);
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
			Hra začne, až ho otevře. Odkaz mu poradí s aplikací i účtem. Čekat tu nemusíš, hru pak najdeš
			v
			<a href="/seznam-her">Moje hry</a>.
		</p>
		{#if canShare}
			<button class="button primary" onclick={share}>Poslat odkaz</button>
		{/if}
		<div class="link">
			<input
				readonly
				value={link}
				aria-label="Odkaz na hru"
				onfocus={(e) => e.currentTarget.select()}
			/>
			<button class={['button', { primary: !canShare }]} onclick={copy}>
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
		{#if installing}
			<p>Nejdřív si dej hru do telefonu. Pak ti dá vědět, když jsi na tahu.</p>
			<InstallGuide />
			<button class="plain" onclick={() => (inBrowser = true)}>Pokračovat bez aplikace</button>
		{:else if !data.user?.email}
			<p>Založ si účet, ať se ke hře vždycky dostaneš. Stačí přezdívka, e-mail a heslo.</p>
			<a class="button primary" href={registration(page.url.pathname)}>Založit účet</a>
			<a href={signIn(page.url.pathname)}>Už účet mám</a>
		{:else}
			<p>Bez časového limitu: na tah může být třeba týden.</p>
			{#if notifications.status === 'off'}
				<button class="button primary" onclick={() => accept(true)} disabled={starting}>
					Zapnout upozornění a hrát
				</button>
				<button class="plain" onclick={() => accept(false)} disabled={starting}>
					Hrát bez upozornění
				</button>
			{:else}
				<button class="button primary" onclick={() => accept(false)} disabled={starting}>
					Začít hru
				</button>
			{/if}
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
	.plain {
		padding: 0.6rem;
		border: 0;
		background: none;
		color: var(--link);
		font: inherit;
		text-decoration: underline;
		cursor: pointer;
	}
	.soft {
		color: var(--ink-soft);
	}
</style>
