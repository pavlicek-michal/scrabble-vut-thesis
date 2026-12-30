<script lang="ts">
	import { page } from '$app/state';
	import Icon from '#lib/components/Icon.svelte';
	import logo from '#lib/images/skrebl.png';

	let { children } = $props();

	const user = $derived(page.data.user);
	const current = (path: string) => (page.url.pathname === path ? 'page' : undefined);
</script>

<header>
	<a class="logo" href="/" aria-label="Skrebl, hlavní stránka"><img src={logo} alt="" /></a>
	<nav>
		<a href="/" aria-current={current('/')}>Hrát</a>
		{#if user}
			<a href="/seznam-her" aria-current={current('/seznam-her')}>Moje hry</a>
		{/if}
	</nav>
	<div class="account">
		{#if user}
			<a class="nickname" href="/nastaveni" aria-current={current('/nastaveni')} title="Nastavení">
				<Icon name="user" />
				<span>{user.nickname}</span>
			</a>
		{/if}
		{#if !user?.email}
			<a class="join" href="/registrace">Založit účet</a>
		{/if}
		{#if !user}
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
		padding: 0;
		margin-left: -8px;
	}
	.logo img {
		height: 46px;
	}
	nav,
	.account {
		display: flex;
	}
	.account {
		margin-left: auto;
		min-width: 0;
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
		.nickname span {
			position: absolute;
			width: 1px;
			clip-path: inset(50%);
		}
		.logo img {
			height: 34px;
		}
	}
</style>
