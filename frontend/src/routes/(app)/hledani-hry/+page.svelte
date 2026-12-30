<script lang="ts">
	// Waiting for an opponent: anybody, or only the person who opens the same link
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { ensureUser } from '#lib/account.ts';
	import { errorText, openSocket } from '#lib/api.ts';
	import Icon from '#lib/components/Icon.svelte';
	import TileWord from '#lib/components/TileWord.svelte';
	import { askForNotifications } from '#lib/game/notification.ts';
	import { playSound } from '#lib/sound.ts';
	import { onMount, untrack } from 'svelte';

	const code = page.url.searchParams.get('kod') ?? '';
	const link = page.url.href;

	let seconds = $state(0);
	let error: string | null = $state(null);
	let copied = $state(false);
	let attempt = $state(0);

	$effect(() => {
		void attempt; // reconnects after a click on the button
		error = null;
		seconds = 0;
		let socket: WebSocket | undefined;
		let left = false;
		let matched = false;
		const path = `/matchmaking?code=${encodeURIComponent(code)}`;
		const opening = untrack(ensureUser).then(() => (left ? undefined : openSocket(path)));
		opening.then(
			(opened) => {
				if (!opened) return;
				if (left) return opened.close();
				socket = opened;
				socket.onmessage = (event) => {
					matched = true;
					playSound('turn');
					void goto(`/hra/${JSON.parse(event.data).gameId}`, { replace: true });
				};
				socket.onclose = () => {
					if (!matched) error = 'Čekání se přerušilo. Možná čekáš i v jiném okně.';
				};
			},
			(cause) => {
				if (!left) error = errorText(cause);
			}
		);
		return () => {
			left = true;
			if (socket) {
				socket.onclose = null;
				socket.close();
			}
		};
	});

	onMount(() => {
		const timer = setInterval(() => seconds++, 1000);
		return () => clearInterval(timer);
	});

	async function copy() {
		await navigator.clipboard.writeText(link);
		copied = true;
		setTimeout(() => (copied = false), 2000);
	}
	const time = $derived(`${Math.floor(seconds / 60)}:${String(seconds % 60).padStart(2, '0')}`);
</script>

<svelte:head><title>{code ? 'Pozvánka' : 'Hledám soupeře'} – Slovosled</title></svelte:head>

<main>
	<div class="tiles"><TileWord word={code ? 'POZVÁNKA' : 'HLEDÁM'} size="min(4.2rem, 11vw)" /></div>
	{#if error}
		<p role="alert">{error}</p>
		<button class="button primary" onclick={() => attempt++}>Zkusit znovu</button>
	{:else if code}
		<h1>Pošli kamarádovi odkaz</h1>
		<p>Jakmile ho otevře, hra začne. Účet k tomu nepotřebuje. Tuhle stránku nech otevřenou.</p>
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
		<p class="soft">Čekám {time}</p>
	{:else}
		<h1>Hledám soupeře</h1>
		<p>Hra začne, jakmile se připojí někdo další. Čekám {time}.</p>
		{#if seconds >= 20}
			<p>Zrovna tu nikdo jiný není. Pozvi kamaráda, nebo si zatím zahraj s počítačem.</p>
		{/if}
		{#if 'Notification' in window && Notification.permission === 'default'}
			<button class="button" onclick={askForNotifications}>Upozornit mě, až budu na tahu</button>
		{/if}
	{/if}
	<a class="button" href="/">Přestat čekat</a>
</main>

<style>
	main {
		display: grid;
		justify-items: center;
		align-content: center;
		gap: 1.1rem;
		min-height: calc(100dvh - var(--topbar));
		padding: 24px 16px;
		text-align: center;
	}
	p {
		max-width: 34rem;
	}
	.tiles {
		margin-bottom: 1rem;
	}
	/* a wave through the tiles, the only sign that something is going on */
	.tiles :global(.tile) {
		animation: wave 2.4s infinite ease-in-out;
	}
	.tiles :global(.tile:nth-child(2)) {
		animation-delay: 0.1s;
	}
	.tiles :global(.tile:nth-child(3)) {
		animation-delay: 0.2s;
	}
	.tiles :global(.tile:nth-child(4)) {
		animation-delay: 0.3s;
	}
	.tiles :global(.tile:nth-child(5)) {
		animation-delay: 0.4s;
	}
	.tiles :global(.tile:nth-child(6)) {
		animation-delay: 0.5s;
	}
	.tiles :global(.tile:nth-child(7)) {
		animation-delay: 0.6s;
	}
	.tiles :global(.tile:nth-child(8)) {
		animation-delay: 0.7s;
	}
	@keyframes wave {
		0%,
		30%,
		100% {
			translate: 0 0;
		}
		15% {
			translate: 0 -18%;
		}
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
