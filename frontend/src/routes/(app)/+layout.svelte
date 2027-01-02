<script lang="ts">
	import { refreshAll } from '$app/navigation';
	import { page } from '$app/state';
	import Icon from '#lib/components/Icon.svelte';
	import { api } from '#lib/api.ts';
	import logo from '#lib/images/logo.svg';
	import { notifications, refreshBadge } from '#lib/notifications.svelte.ts';
	import { lateAnswer } from '#lib/load.ts';
	import { onMount } from 'svelte';
	import { server } from '#lib/connection.svelte.ts';

	let { children } = $props();

	const signedIn = $derived(Boolean(page.data.user?.email));
	$effect(() => {
		if (signedIn) void notifications.refresh();
	});

	// the number on the icon of the app
	$effect(() => {
		if (!signedIn) return;
		const refresh = () => void (document.hidden || refreshBadge());
		refresh();
		document.addEventListener('visibilitychange', refresh);
		return () => document.removeEventListener('visibilitychange', refresh);
	});

	const user = $derived(page.data.user);
	const current = (path: string) => (page.url.pathname === path ? 'page' : undefined);

	// the page started with what it remembered, now the server has answered
	onMount(async () => {
		if (!page.data.stale) return;
		await lateAnswer();
		if (server.reachable) await refreshAll();
	});

	const RETRY = 15_000;
	$effect(() => {
		if (server.reachable) return;
		const ask = async () => {
			await api.me(fetch).catch(() => null);
			// the page was opened during the outage
			if (server.reachable && page.data.stale) await refreshAll();
		};
		const timer = setInterval(ask, RETRY);
		window.addEventListener('online', ask);
		return () => {
			clearInterval(timer);
			window.removeEventListener('online', ask);
		};
	});
</script>

<header>
	<a class="logo" href="/" aria-label="Slovosled, hlavní stránka"><img src={logo} alt="" /></a>
	<nav>
		{#if user?.email}
			<a href="/seznam-her" aria-current={current('/seznam-her')}>Moje hry</a>
		{/if}
		<a href="/slovnik" aria-current={current('/slovnik')}>Slovník</a>
	</nav>
	<div class="account">
		{#if user?.email}
			<a class="nickname" href="/nastaveni" aria-current={current('/nastaveni')} title="Nastavení">
				<Icon name="user" />
				<span>{user.nickname}</span>
			</a>
		{/if}
		<span role="status">
			{#if !server.reachable}<span class="offline">Nepřipojeno k serveru</span>{/if}
		</span>
		{#if server.reachable && !user?.email}
			<a class="join" href="/prihlaseni">Přihlásit se</a>
		{/if}
	</div>
</header>

{@render children()}

<style>
	header {
		display: flex;
		align-items: stretch;
		gap: 0.5rem;
		height: var(--topbar);
		padding-inline: 20px;
		background-color: var(--tile);
		color: #fff;
	}
	/* a game on a phone has its score there, see Stage.svelte */
	@media (max-width: 899px) and (max-aspect-ratio: 5/4), (max-width: 639px) {
		:global(body:has(main.stage)) header {
			display: none;
		}
	}
	a {
		display: flex;
		align-items: center;
		padding-inline: 0.8rem;
		color: inherit;
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
	}
	a:hover {
		background-color: rgb(255 255 255 / 0.12);
	}
	a:focus-visible {
		outline-color: #fff;
		outline-offset: -4px;
	}
	[aria-current] {
		box-shadow: inset 0 -4px 0 var(--board);
	}
	.logo {
		padding: 0 0.6rem;
		margin-left: -0.6rem;
	}
	.logo img {
		height: 30px;
	}
	nav,
	.account {
		display: flex;
	}
	.account {
		margin-left: auto;
		min-width: 0;
	}
	[role='status'] {
		align-self: center;
	}
	.offline {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.15rem 0.7rem;
		border-radius: var(--radius);
		background-color: #fff;
		color: #14291a;
		font-size: 0.9rem;
		font-weight: 600;
		white-space: nowrap;
	}
	.offline::before {
		width: 9px;
		height: 9px;
		border-radius: 50%;
		background-color: #c4262c;
		content: '';
	}
	.nickname {
		gap: 0.4rem;
		min-width: 0;
	}
	.nickname span {
		overflow: hidden;
		text-overflow: ellipsis;
	}
	@media (max-width: 560px) {
		header {
			gap: 0;
			padding-inline: 8px;
		}
		a {
			padding-inline: 0.55rem;
			font-size: 0.9rem;
		}
		.logo {
			margin-left: 0;
		}
		/* the header has no room for it */
		.offline {
			position: fixed;
			bottom: calc(12px + env(safe-area-inset-bottom));
			left: 50%;
			z-index: 5;
			translate: -50%;
			box-shadow: 0 2px 10px rgb(0 0 0 / 0.3);
		}
		.nickname span {
			position: absolute;
			width: 1px;
			clip-path: inset(50%);
		}
		.logo img {
			height: 20px;
		}
	}
	@media (max-width: 350px) {
		header {
			padding-inline: 4px;
		}
		a {
			padding-inline: 0.35rem;
			font-size: 0.84rem;
		}
		.logo {
			padding-inline: 0.3rem;
		}
		.logo img {
			height: 17px;
		}
	}
</style>
