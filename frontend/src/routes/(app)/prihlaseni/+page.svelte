<script lang="ts">
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { returnPath, registration } from '#lib/account.ts';
	import { api } from '#lib/api.ts';
	import AuthPage from '#lib/components/AuthPage.svelte';
	import { onMount } from 'svelte';

	let email = $state('');
	let password = $state('');

	let canRecover = $state(false);
	onMount(async () => {
		canRecover = await api.canRecover().then(
			({ available }) => available,
			() => false
		);
	});

	async function login() {
		await api.login(email, password);
		await goto(returnPath(page.url), { refreshAll: true });
	}
</script>

<AuthPage title="Přihlášení" submit="Přihlásit se" word="ZPĚT" bind:password onsubmit={login}>
	{#snippet fields()}
		<div class="field">
			<label for="email">E-mail</label>
			<input type="email" id="email" bind:value={email} required autocomplete="email" />
		</div>
	{/snippet}
	{#snippet footer()}
		{#if canRecover}<p><a href="/zapomenute-heslo">Zapomenuté heslo?</a></p>{/if}
		<p>Nemáš účet? <a href={registration(returnPath(page.url))}>Založ si ho</a>.</p>
	{/snippet}
</AuthPage>
