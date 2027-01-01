<script lang="ts">
	// What somebody invited has to do: install the app, make an account, allow notifications, join
	import { page } from '$app/state';
	import { registration, signIn } from '#lib/account.ts';
	import { installation } from '#lib/install.svelte.ts';
	import { notifications } from '#lib/notifications.svelte.ts';
	import { onDestroy } from 'svelte';
	import InstallGuide from './InstallGuide.svelte';
	import NotificationHelp from './NotificationHelp.svelte';

	type Props = {
		/** What they should know before they join. */
		text: string;
		labels: { join: string; notify: string; silent: string };
		onjoin: () => Promise<void>;
	};
	let { text, labels, onjoin }: Props = $props();

	let starting = $state(false);
	/** The player doesn't want to install the app. */
	let inBrowser = $state(false);
	const installing = $derived(!inBrowser && Boolean(installation.way || installation.done));

	/** The answer to the browser can come when the player is already in the game. */
	let gone = false;
	onDestroy(() => (gone = true));

	async function join(notify: boolean) {
		// the browser may hide its question, the game can start without an answer
		if (notify) await notifications.enable();
		if (starting || gone) return;
		starting = true;
		await onjoin();
		starting = false;
	}
</script>

{#if installing}
	<p>Nejdřív si dej hru do telefonu. Pak ti dá vědět, když jsi na tahu.</p>
	<InstallGuide />
	<button class="plain" onclick={() => (inBrowser = true)}>Pokračovat bez aplikace</button>
{:else if !page.data.user?.email}
	<p>Založ si účet, ať se ke hře vždycky dostaneš.</p>
	<a class="button primary" href={registration(page.url.pathname)}>Založit účet</a>
	<a href={signIn(page.url.pathname)}>Už účet mám</a>
{:else}
	<p>{text}</p>
	{#if notifications.status === 'off'}
		<NotificationHelp />
		<button
			class="button primary"
			onclick={() => join(true)}
			disabled={starting || notifications.step === 'asking'}
		>
			{labels.notify}
		</button>
		<button class="plain" onclick={() => join(false)} disabled={starting}>{labels.silent}</button>
	{:else}
		<button class="button primary" onclick={() => join(false)} disabled={starting}>
			{labels.join}
		</button>
	{/if}
{/if}

<style>
	p {
		max-width: 34rem;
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
</style>
